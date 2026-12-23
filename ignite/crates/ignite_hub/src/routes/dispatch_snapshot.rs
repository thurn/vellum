//! Observe the next hand-off without reserving a ticket or updating the dispatch queue.

use ignite_core::dispatch::{self, ReadyTicket};
use ignite_core::dispatch_pressure::{Budget, HandoffWait};
use ignite_core::fleet::MachineState;
use ignite_core::protocol::hub::{Heartbeat, MachineFree, ProviderOffer, Room};
use ignite_core::protocol::machine_state::{
    MachineSample, MachineSnapshot, PROVIDER_WAIT, StartBlock,
};
use ignite_core::shares;
use ignite_core::time::Timestamp;
use ignite_store::hub::{emergency, machine_asks, machine_snapshots};
use ignite_store::{Result, StoreError};
use rusqlite::Connection;

use super::{
    Snapshot, capacity, dispatch_groups, fleet, fleet_settings, held, history, improvements_due,
    landed_files, mix, provider_usage,
};

pub(in crate::routes::dispatch) fn record(
    conn: &mut Connection,
    beat: &Heartbeat,
    sample: &MachineSample,
    now: Timestamp,
) -> Result<()> {
    let mut snapshot = MachineSnapshot {
        at: now,
        free_disk_gib: sample.pressure.free_gb,
        reclaimable: sample.reclaimable,
        last_disk_cleanup_at: sample.last_disk_cleanup_at,
        next_ticket: None,
        next_ticket_disk_gib: None,
        start_block: None,
        start_reason: None,
        cpu_percent: sample.cpu_percent,
        queued_cores: sample.queued_cores,
        swap_used_mb: sample.swap_used_mb,
        idle_workers: sample.idle_workers,
        working_workers: 0,
        stalled_workers: 0,
        down_workers: 0,
        ready_tickets: 0,
        active_memory_pressure: sample.active_memory_pressure,
        fseventsd_rss_mib: sample.fseventsd_rss_mib,
        state_free_bytes: sample.state_free_bytes,
        urgent_wait: None,
    };
    // Keep the queue and capacity reads consistent. Release the read snapshot before writing
    // so a dispatch on another connection cannot prevent upgrading this transaction.
    let tx = conn.unchecked_transaction()?;
    project_next_start(&tx, beat, sample, &mut snapshot)?;
    tx.commit()?;
    for worker in &beat.workers {
        match worker.state.as_str() {
            "working" | "reserved" => snapshot.working_workers += 1,
            "stalled" => snapshot.stalled_workers += 1,
            "down" => snapshot.down_workers += 1,
            _ => {}
        }
    }
    machine_snapshots::record(
        conn,
        beat.machine.as_str(),
        &snapshot,
        beat.capacity.as_ref(),
    )
}

fn project_next_start(
    conn: &Connection,
    beat: &Heartbeat,
    sample: &MachineSample,
    result: &mut MachineSnapshot,
) -> Result<()> {
    let now = result.at;
    let machine = beat.machine.as_str();
    let (name, os, families) = fleet::dispatch_capabilities(conn, machine)?
        .ok_or_else(|| StoreError::Invalid(format!("unknown machine {machine}")))?;
    let settings = fleet_settings::settings(conn)?;
    let state = settings.machine(&name).state;
    let (pause, master_only) = pauses(conn, state, sample, now)?;
    if let Some((block, reason)) = &pause {
        result.start_block = Some(*block);
        result.start_reason = Some(reason.clone());
    }
    let room = providers_run(conn, machine, &sample.room)?;
    if room.providers.is_empty() {
        if pause.is_none() {
            result.start_block = Some(StartBlock::Workers);
            result.start_reason = Some(format!("Every ticket {PROVIDER_WAIT}: it offers none"));
        }
        return Ok(());
    }

    let mut free = machine_free(beat, sample, os, families, name);
    let queue = Snapshot::load(conn, now)?;
    free.offers = queue
        .requirements
        .routing
        .offers(free.name.as_deref().unwrap_or(machine));
    let history = history(conn, machine)?;
    let landed = landed_files(conn)?;
    let capacity = capacity::read(
        conn,
        machine,
        &history,
        &landed,
        now,
        &queue.requirements,
        queue.budget(conn, Some(&sample.pressure), &free, &landed, now)?,
    )?;
    free.free_cores = dispatch::room(&free, &capacity.cores);
    let fallback = (state == MachineState::ChecksOnly)
        .then(|| held::Fallback::load(conn, &settings, &queue.heard, &free, now))
        .transpose()?;
    let mut ready = queue.ready_tickets(conn, &history, &landed, now, fallback.as_ref());
    let order = dispatch_groups(&queue, &mut ready);
    let holds = provider_usage::held(conn, &settings, now)?;
    let loads = mix::loads(conn, &settings, &holds, &room, now)?;
    let pending = mix::pending(conn, machine, now)?;
    let holds_one = held::holds_one(conn, machine)?;
    let choose = |ticket: &ReadyTicket, offered: &[ProviderOffer]| {
        ignite_core::mix::choose(
            &loads,
            offered,
            dispatch::label(&ticket.labels, "tier:"),
            &ticket.pins,
        )
        .map(|_| ())
    };
    let mut no_provider = None;
    let mut ordered = dispatch::order(&ready, &order, improvements_due(conn, machine)?);
    ordered.sort_by_key(|(ticket, _)| capacity.budget.borrows_stall_slot(ticket));
    let candidates = ordered
        .into_iter()
        .map(|(ticket, _)| ticket)
        .filter(|ticket| {
            dispatch::platform_fits(&free, ticket)
                && ticket
                    .pins
                    .admits_machine(free.name.as_deref().unwrap_or(machine))
        })
        .filter(|ticket| {
            // A ticket counts when a provider the machine runs could take it, even one the daemon
            // does not offer this minute. Usage holds and provider settings still leave it out.
            let fits = choose(ticket, &room.providers);
            if let Err(reason) = &fits {
                no_provider
                    .get_or_insert_with(|| format!("No provider can take {}: {reason}", ticket.id));
            }
            fits.is_ok()
        });
    let budget = &capacity.budget;
    let adaptive = crate::routes::dispatch::adaptive::load(conn, now)?;
    let (next, urgent) = first_starts(result, candidates, |ticket| {
        held_back(pause.as_ref(), master_only.as_ref(), ticket).or_else(|| {
            let waits = ticket_block(
                &free, sample, ticket, budget, &adaptive, state, pending, holds_one,
            );
            provider_block(
                ticket,
                &sample.room,
                |offered| choose(ticket, offered),
                waits,
            )
        })
    });
    record_next(result, next, no_provider);
    result.urgent_wait = urgent_wait(result, urgent);
    Ok(())
}

/// A ticket and what blocks it on this machine, if anything.
type Start<'a> = (&'a ReadyTicket, Option<(StartBlock, String)>);

/// Counts the candidates and returns two of them: the next start (the first that nothing blocks,
/// or else the first), and the first urgent ticket. `ignite status` says why the urgent one waits
/// even when another ticket is the next start, because a ready urgent fix that no machine takes
/// is the first thing an operator needs to see.
fn first_starts<'a>(
    result: &mut MachineSnapshot,
    candidates: impl Iterator<Item = &'a ReadyTicket>,
    block_of: impl Fn(&ReadyTicket) -> Option<(StartBlock, String)>,
) -> (Option<Start<'a>>, Option<Start<'a>>) {
    let mut next: Option<Start<'a>> = None;
    let mut urgent = None;
    for ticket in candidates {
        result.ready_tickets += 1;
        let settled = matches!(next, Some((_, None)));
        let first_urgent = urgent.is_none() && shares::urgent(ticket.allocation);
        if settled && !first_urgent {
            continue;
        }
        let block = block_of(ticket);
        if first_urgent {
            urgent = Some((ticket, block.clone()));
        }
        if !settled && (next.is_none() || block.is_none()) {
            next = Some((ticket, block));
        }
    }
    (next, urgent)
}

/// Why the first urgent ticket would not start on this machine, unless it is the next start or
/// nothing blocks it. The reason names the ticket, so an operator reading `ignite status` sees
/// which fix waits and for what.
fn urgent_wait(result: &MachineSnapshot, urgent: Option<Start<'_>>) -> Option<String> {
    let (ticket, block) = urgent?;
    let (_, reason) = block?;
    if result.next_ticket.as_ref() == Some(&ticket.id) {
        return None;
    }
    let reason = if reason.starts_with(ticket.id.as_str()) {
        reason
    } else {
        format!("{} waits: {reason}", ticket.id)
    };
    Some(format!(
        "{reason} (allocation {}, not placed here)",
        ticket.allocation
    ))
}

/// Records the next ticket and its block. With no ticket to name, a provider that could take no
/// ticket is the reason, unless the machine is paused.
fn record_next(
    result: &mut MachineSnapshot,
    next: Option<(&ReadyTicket, Option<(StartBlock, String)>)>,
    no_provider: Option<String>,
) {
    if let Some((ticket, block)) = next {
        result.next_ticket = Some(ticket.id.clone());
        if let Some((block, reason)) = block {
            result.start_block = Some(block);
            result.start_reason = Some(reason);
        }
    } else if result.start_reason.is_none()
        && let Some(reason) = no_provider
    {
        result.start_block = Some(StartBlock::Workers);
        result.start_reason = Some(reason);
    }
}

/// The providers the machine runs: those its daemon offers now, then those it offered in its
/// latest `POST /next` and does not offer now.
///
/// A daemon offers a provider only after the provider's probe has passed since the daemon
/// started, and while the provider is on no CLI hold or recent refusal. Every daemon restart
/// therefore leaves the heartbeat's room empty for a few minutes. Before this fallback the
/// snapshot then said "No eligible ticket" while dozens of tickets waited for the machine. A
/// daemon asks only while it offers a provider, so its latest ask names the providers it runs, as
/// the `available` page reads them.
fn providers_run(conn: &Connection, machine: &str, now: &Room) -> Result<Room> {
    let mut room = now.clone();
    let asked = machine_asks::latest(conn, machine)?
        .and_then(|ask| ask.free.room)
        .map(|asked| asked.providers)
        .unwrap_or_default();
    for offer in asked {
        if !room.providers.iter().any(|known| known.name == offer.name) {
            room.providers.push(offer);
        }
    }
    Ok(room)
}

/// `waits`, the ticket's other start block, preceded by a provider block when no provider the
/// daemon offers now can take the ticket.
fn provider_block(
    ticket: &ReadyTicket,
    now: &Room,
    choose: impl Fn(&[ProviderOffer]) -> std::result::Result<(), String>,
    waits: Option<(StartBlock, String)>,
) -> Option<(StartBlock, String)> {
    let detail = if now.providers.is_empty() {
        "it offers none, as after a restart until a probe passes".to_owned()
    } else {
        match choose(&now.providers) {
            Ok(()) => return waits,
            Err(reason) => reason,
        }
    };
    let mut reason = format!("{} {PROVIDER_WAIT}: {detail}", ticket.id);
    if let Some((_, more)) = waits {
        let prefix = format!("{} ", ticket.id);
        reason.push_str(" · ");
        reason.push_str(more.strip_prefix(&prefix).unwrap_or(&more));
    }
    Some((StartBlock::Workers, reason))
}

/// What the machine has free, as dispatch would see it in an ask carrying this heartbeat's sample.
fn machine_free(
    beat: &Heartbeat,
    sample: &MachineSample,
    os: ignite_core::config::Os,
    families: Vec<String>,
    name: String,
) -> MachineFree {
    MachineFree {
        machine: beat.machine.clone(),
        os,
        idle_workers: Vec::new(),
        free_ticket_trees: sample.free_ticket_trees,
        free_cores: 0.0,
        admit_cores: Some(f64::from(sample.admit_cores)),
        pressure: None,
        families,
        name: Some(name),
        justiciar_only: false,
        master_only: false,
        explain: false,
        room: None,
        offers: None,
        cloud: false,
        refuse_paths: Vec::new(),
    }
}

/// A start block and the reason the snapshot records for it.
type Block = (StartBlock, String);

/// The machine's own pause ([`pause_block`]) and the fleet's master-only pause
/// ([`master_only_block`]).
fn pauses(
    conn: &Connection,
    state: MachineState,
    sample: &MachineSample,
    now: Timestamp,
) -> Result<(Option<Block>, Option<Block>)> {
    Ok((
        pause_block(conn, state, sample, now)?,
        master_only_block(conn, now)?,
    ))
}

fn pause_block(
    conn: &Connection,
    state: MachineState,
    sample: &MachineSample,
    now: Timestamp,
) -> Result<Option<(StartBlock, String)>> {
    if let Some(emergency) = emergency::dispatch_hold(conn, now)? {
        return Ok(Some((
            StartBlock::Emergency,
            format!("Emergency {}", emergency.ticket),
        )));
    }
    if state == MachineState::Off || fleet::paused_everywhere(conn, now)? {
        let reason = if state == MachineState::Off {
            "This machine is off"
        } else {
            "Hand-offs are paused across the fleet"
        };
        return Ok(Some((StartBlock::Paused, reason.to_owned())));
    }
    Ok(sample.draining.then(|| {
        (
            StartBlock::Draining,
            "Waiting for running commands before a restart".to_owned(),
        )
    }))
}

/// The block on every ticket that does not hold `master` back while
/// `ignite pool pause --all --except-holding-master` is in force. `POST /next` offers such a
/// ticket to no machine then (`held::paused`), so naming it with no block would report idle
/// workers beside work they may not take.
fn master_only_block(conn: &Connection, now: Timestamp) -> Result<Option<(StartBlock, String)>> {
    Ok(fleet::paused_except_master(conn, now)?.then(|| {
        (
            StartBlock::Paused,
            "Hand-offs are paused across the fleet except tickets that hold master back".to_owned(),
        )
    }))
}

/// The machine's pause, else the master-only pause unless `ticket` holds `master` back.
fn held_back(
    pause: Option<&(StartBlock, String)>,
    master_only: Option<&(StartBlock, String)>,
    ticket: &ReadyTicket,
) -> Option<(StartBlock, String)> {
    pause
        .or_else(|| master_only.filter(|_| !held::holds_master(ticket)))
        .cloned()
}

#[allow(clippy::too_many_arguments)]
fn ticket_block(
    free: &MachineFree,
    sample: &MachineSample,
    ticket: &ReadyTicket,
    budget: &Budget<'_>,
    adaptive: &crate::routes::dispatch::adaptive::Snapshot,
    state: MachineState,
    pending: u32,
    holds_one: bool,
) -> Option<(StartBlock, String)> {
    let master_blocker = held::holds_master(ticket);
    let backlog = sample.pressure.queue_backlogged();
    let fallback = state == MachineState::ChecksOnly;
    let pressure_block = || {
        budget
            .blocked(
                ticket,
                free.name.as_deref().unwrap_or(free.machine.as_str()),
            )
            .and_then(|HandoffWait { block, reason }| block.map(|block| (block, reason)))
    };
    // Only a checks-only machine limits itself to one ticket holding master back or verifying
    // a staging failure.
    let one_at_a_time = holds_one && fallback;
    let checks_only_work = master_blocker || (fallback && ticket.baseline_verification);
    if (backlog || fallback || sample.shared_failure.is_some())
        && (one_at_a_time || !checks_only_work)
    {
        return if let Some(reason) = &sample.shared_failure {
            Some((StartBlock::SharedFailure, reason.clone()))
        } else if backlog && !master_blocker {
            pressure_block()
        } else if backlog {
            Some((
                StartBlock::Pacing,
                format!("{} {}", ticket.id, sample.pressure.backlog_reason()),
            ))
        } else {
            Some((
                StartBlock::Paused,
                "Checks-only mode allows one ticket holding master back or verifying a staging \
                 failure"
                    .to_owned(),
            ))
        };
    }
    if free.free_ticket_trees == 0 {
        return Some((StartBlock::Trees, "No ticket tree is free".to_owned()));
    }
    if sample.room.memory_pressed {
        return Some((
            StartBlock::Memory,
            "Memory pressure prevents new workers".to_owned(),
        ));
    }
    if pending >= sample.room.start && !master_blocker {
        return Some((
            StartBlock::Workers,
            "No room to start another worker".to_owned(),
        ));
    }
    if !dispatch::cores_fit(free, ticket) {
        return Some((
            StartBlock::Cores,
            format!(
                "Needs {:.1} cores, {:.1} free",
                ticket.expected_cores,
                free.free_cores.max(0.0)
            ),
        ));
    }
    pressure_block().or_else(|| {
        adaptive
            .blocked(ticket, Some(free.os), free.cloud)
            .map(|reason| (StartBlock::Pacing, reason))
    })
}
