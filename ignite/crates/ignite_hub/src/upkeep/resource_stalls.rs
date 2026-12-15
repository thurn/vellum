//! Escalate sustained symptoms of stalled dispatch, disk cleanup, or start pacing.

use ignite_core::capacity::BYTES_PER_GIB;
use ignite_core::config::Os;
use ignite_core::dispatch_pressure::{
    BUILD_LIMIT_WAIT, BUILD_QUEUE_RECOVERY_WAIT, BUILD_QUEUE_WAIT, BUILD_SLOT_WAIT,
    RESOURCE_DRAIN_WAIT,
};
use ignite_core::protocol::hub::shed::ShedOrder;
use ignite_core::protocol::machine_state::{MachineSnapshot, PROVIDER_WAIT, StartBlock};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_core::time::Timestamp;
use ignite_core::tipround::{DeferredPlatform, OWED_LIMIT_S, format_age};
use ignite_store::Result;
use ignite_store::hub::{
    batch, candidate_round, fleet, fleet_settings, machine_snapshots, rows, shed, tickets,
};
use rusqlite::Connection;

use super::clearing::HOLD_SECONDS;
use super::filing::{Filed, UPKEEP};
use super::justiciar;
use crate::routes::dispatch::{is_stall_priority, stall_shed_candidate};

const IDLE_SECONDS: f64 = 10.0 * 60.0;
const DISK_SECONDS: f64 = 15.0 * 60.0;
const PRESSURE_SECONDS: f64 = 30.0 * 60.0;
/// How long a stall-priority ticket may wait with no free build slot before upkeep sheds a held
/// build ticket that cannot land under the current freeze or hold.
const STALL_SHED_SECONDS: f64 = 15.0 * 60.0;

/// A minute is expected between samples. Allow heartbeat jitter and one missed sample.
const SAMPLE_GAP_SECONDS: f64 = 120.0;
/// Older daemons measured reclaimable disk hourly. Allow one late measurement.
const RECLAIMABLE_MAX_AGE_SECONDS: f64 = 2.0 * 3_600.0;
/// With slot-based admission there is no byte target. Watch for cleanup that leaves
/// the worktree volume critically low while work is waiting.
const LOW_DISK_GIB: u64 = 10;
/// Comment at most once for each quarter hour of new evidence.
const SIGHTING_MILLIS: i64 = 15 * 60 * 1_000;

#[derive(Clone, Copy)]
pub(super) enum Invariant {
    Idle,
    Disk,
    Pressure,
}

impl Invariant {
    fn name(self) -> &'static str {
        match self {
            Self::Idle => "idle-with-work",
            Self::Disk => "disk-handling-stalled",
            Self::Pressure => "oversubscription-persisting",
        }
    }

    pub(super) fn from_subject(subject: &str) -> Option<(Self, &str)> {
        let (name, machine) = subject.strip_prefix("resource:")?.split_once('@')?;
        let invariant = match name {
            "idle-with-work" => Self::Idle,
            "disk-handling-stalled" => Self::Disk,
            "oversubscription-persisting" => Self::Pressure,
            _ => return None,
        };
        Some((invariant, machine))
    }

    fn title(self) -> &'static str {
        match self {
            Self::Idle => "Workers idle with work",
            Self::Disk => "Disk handling stalled",
            Self::Pressure => "Oversubscription persisting",
        }
    }

    fn seconds(self) -> f64 {
        match self {
            Self::Idle => IDLE_SECONDS,
            Self::Disk => DISK_SECONDS,
            Self::Pressure => PRESSURE_SECONDS,
        }
    }

    fn handler(self) -> &'static str {
        match self {
            Self::Idle => "The dispatch loop should keep ready work moving when workers are idle.",
            Self::Disk => {
                "Build-output cleanup and disk admission should restore enough disk for starts."
            }
            Self::Pressure => {
                "Start pacing and the scheduler should give sustained pressure time to drain."
            }
        }
    }
}

/// Subject prefix for overdue native coverage repair alerts (`native-sweep/<platform>/<family>`).
pub(super) const NATIVE_SWEEP_PREFIX: &str = "native-sweep/";

/// Subject prefix for owed tip coverage that the tip rounds' own catch-up has not cleared
/// (`owed-coverage/<platform>`).
const OWED_COVERAGE_PREFIX: &str = "owed-coverage/";

/// How long a family may stay owed in tip coverage before upkeep files a ticket for it. Once a
/// family has been owed for [`OWED_LIMIT_S`], tip rounds already run its checks first and to the
/// end even when a newer tip arrives, so a ticket at that point only duplicates the daemon's own
/// remedy. On 2026-12-15 upkeep filed one high-tier P0 ticket per family as soon as it passed
/// [`OWED_LIMIT_S`]: 17 Linux families and one macOS family, all behind the same overloaded
/// Linux host, and each ticket's worker was told to run the checks the daemon was about to run.
/// Two more days gives the catch-up time to finish before a person-level diagnosis is asked for.
pub(super) const OWED_ESCALATE_S: f64 = OWED_LIMIT_S + 2.0 * 24.0 * 60.0 * 60.0;

/// The platform of an owed-coverage subject. A subject filed before tickets were per platform
/// (`owed-coverage/<platform>/<family>`) names its platform the same way.
pub(super) fn parse_owed_coverage(subject: &str) -> Option<Os> {
    let rest = subject.strip_prefix(OWED_COVERAGE_PREFIX)?;
    let platform = rest.split_once('/').map_or(rest, |(platform, _)| platform);
    match platform {
        "macos" => Some(Os::Macos),
        "windows" => Some(Os::Windows),
        "linux" => Some(Os::Linux),
        _ => None,
    }
}

/// The families of `gap` owed for at least [`OWED_ESCALATE_S`] at `now`, oldest first. A family
/// with no recorded start counts as owed since the gap began, which is at least that long.
fn stuck(gap: &DeferredPlatform, now: Timestamp) -> Vec<&str> {
    let mut stuck: Vec<(Option<Timestamp>, &str)> = gap
        .families
        .iter()
        .map(|family| (gap.owed_since.get(family).copied(), family.as_str()))
        .filter(|(since, _)| since.is_none_or(|since| now.seconds_since(since) >= OWED_ESCALATE_S))
        .collect();
    stuck.sort();
    stuck.into_iter().map(|(_, family)| family).collect()
}

/// Whether `platform` no longer has a family owed for [`OWED_ESCALATE_S`].
pub(super) fn owed_coverage_cleared(
    conn: &Connection,
    platform: Os,
    now: Timestamp,
) -> Result<bool> {
    let coverage = ignite_store::hub::tip_coverage::get(conn, now)?;
    if coverage.unregistered.contains(&platform) {
        return Ok(true);
    }
    Ok(coverage
        .platforms
        .get(&platform)
        .and_then(|verification| verification.deferred.as_ref())
        .is_none_or(|gap| stuck(gap, now).is_empty()))
}

/// The platform's canonical verifier when it alone can take a repair for `families` now: it is
/// registered for `platform`, runs every one of the families (an empty list means every family)
/// and is online and not switched off or stuck. `None` leaves the repair open to any machine,
/// such as when no canonical host is set or the host is unavailable. A Mac cannot produce Linux
/// passes, and on 2026-12-15 at 12:55 PM Pacific the hub sent such repairs to Macs.
fn eligible_verifier(
    conn: &Connection,
    platform: Os,
    families: &[&str],
    now: Timestamp,
) -> Result<Option<String>> {
    let Some(host) = candidate_round::policy(conn)?
        .and_then(|policy| policy.candidate.canonical_hosts.get(&platform).cloned())
    else {
        return Ok(None);
    };
    let settings = fleet_settings::settings(conn)?;
    let stuck = fleet_settings::storage_stuck_map(conn)?;
    for machine in fleet::machines(conn)? {
        if !machine.name.eq_ignore_ascii_case(&host)
            || machine.os != platform.as_str()
            || !fleet_settings::machine_online_and_active(&machine, &settings, &stuck, now)
        {
            continue;
        }
        let (_, runs) = fleet::parse_dispatch_capabilities(&machine.os, &machine.families)?;
        if runs.is_empty()
            || families
                .iter()
                .all(|family| runs.iter().any(|r| r == family))
        {
            return Ok(Some(machine.name));
        }
    }
    Ok(None)
}

/// Files one ticket per platform whose tip coverage still owes a family after
/// [`OWED_ESCALATE_S`], listing every such family. The ticket asks why the catch-up is not
/// finishing, since running the checks is what tip rounds already do for an overdue family.
fn file_owed_coverage(conn: &mut Connection, now: Timestamp, filed: &mut Vec<Filed>) -> Result<()> {
    let coverage = ignite_store::hub::tip_coverage::get(conn, now)?;
    for (platform, verification) in &coverage.platforms {
        if coverage.unregistered.contains(platform) {
            continue;
        }
        let Some(gap) = &verification.deferred else {
            continue;
        };
        let families = stuck(gap, now);
        if families.is_empty() {
            continue;
        }
        let list = families
            .iter()
            .map(|family| format!("`{family}` ({})", gap.owed_age(family, now)))
            .collect::<Vec<_>>()
            .join(", ");
        let host = eligible_verifier(conn, *platform, &families, now)?;
        filed.push(justiciar::file_resource_stall_on(
            conn,
            &format!("{OWED_COVERAGE_PREFIX}{platform}"),
            gap.since.to_string(),
            format!("Owed tip coverage on {platform} is not catching up"),
            format!(
                "Tip coverage on {platform} has owed these families for over {} each: {list} \
                 (unverified since `{}`; last verified `{}`). Tip rounds already run an owed \
                 family's checks first and to the end once it has been owed for {}, so these \
                 should have cleared on their own. Find why they did not, such as a host without \
                 capacity, a check that never finishes or a scheduling fault, and fix that. Do \
                 not run the families by hand.",
                format_age(OWED_ESCALATE_S),
                gap.since,
                gap.last_good,
                format_age(OWED_LIMIT_S),
            ),
            host.as_deref(),
            now,
        )?);
    }
    Ok(())
}

pub(super) fn file(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    let mut filed = Vec::new();
    for row in ignite_store::hub::tip_coverage::native::active(conn)? {
        if !row.repair(now) {
            continue;
        }
        if row.schedule.cloud && !ignite_store::hub::audits::nightly::cloud_available(conn, now)? {
            continue;
        }
        let family = &row.schedule.family;
        let platform = row.schedule.platform.as_str();
        let host = row.schedule.host.as_deref().unwrap_or("no eligible host");
        let age = format_age(row.overdue(now));
        filed.push(justiciar::file_resource_stall(
            conn,
            &format!("{NATIVE_SWEEP_PREFIX}{platform}/{family}"),
            row.due.millis().to_string(),
            format!("Restore {family} coverage on {platform}"),
            format!(
                "The scheduled checks of `{family}` on {platform} are {age} overdue. The assigned host is {host}. {} of {} checks passed. The last report was {}. Restore the host or its capacity and verify a full sweep on master. If the required platform remains offline, record an explicit operator waiver before closing this ticket.",
                row.passed,
                row.total,
                row.failure.as_deref().unwrap_or("unavailable")
            ),
            now,
        )?);
    }
    file_owed_coverage(conn, now, &mut filed)?;
    for machine in fleet::machines(conn)? {
        let samples = samples(conn, &machine.id, now)?;
        let Some(latest) = fresh_latest(&samples, now) else {
            continue;
        };
        shed_for_stall(conn, &machine, &samples, latest, now)?;

        let disk_short = tail_since(&samples, disk_short);
        let reclaimable = tail_since(&samples, enough_to_reclaim);
        let cleanup = disk_short.and_then(|since| {
            latest
                .last_disk_cleanup_at
                .filter(|&at| since <= at && at <= latest.at)
        });

        // Give actionable disk stalls to the disk handler. Without disk evidence, idle
        // workers still report a dispatch stall even when disk is the recorded blocker.
        let idle = if reclaimable.is_some() || cleanup.is_some() {
            None
        } else {
            tail_since(&samples, |sample| {
                // Admission is already responding to pressure when the block and
                // readings agree. Idle workers in that sample still cannot confirm recovery.
                let pressure_blocked = matches!(
                    sample.start_block,
                    Some(StartBlock::Pacing | StartBlock::Memory)
                ) && over_limit(sample, &machine);
                idle_dispatch_observable(sample) && idle_with_work(sample) && !pressure_blocked
            })
        };
        let disk = if cleanup.is_some() {
            disk_short
        } else {
            reclaimable
        };
        let pressure = tail_since(&samples, |sample| over_limit(sample, &machine));
        for (invariant, since) in [
            (Invariant::Idle, idle),
            (Invariant::Disk, disk),
            (Invariant::Pressure, pressure),
        ] {
            if let Some(since) =
                since.filter(|since| latest.at.seconds_since(*since) >= invariant.seconds())
            {
                filed.push(report(
                    conn, &machine, invariant, since, latest, cleanup, now,
                )?);
            }
        }
    }
    Ok(filed)
}

pub(super) fn recovered(
    conn: &Connection,
    machine: &rows::Machine,
    invariant: Invariant,
    now: Timestamp,
) -> Result<bool> {
    let samples = samples(conn, &machine.id, now)?;
    let Some(latest) = fresh_latest(&samples, now) else {
        return Ok(false);
    };
    let healthy = |sample: &MachineSnapshot| match invariant {
        Invariant::Idle => idle_dispatch_observable(sample) && !idle_with_work(sample),
        Invariant::Disk => {
            dispatch_observable(sample)
                && !disk_blocked(sample)
                && (sample.ready_tickets == 0
                    || sample.free_disk_gib.is_some_and(|free| {
                        sample
                            .next_ticket_disk_gib
                            .map_or(free > LOW_DISK_GIB, |needed| free >= needed)
                    }))
        }
        Invariant::Pressure => {
            !intentionally_stopped(sample)
                && !queue_over_cores(sample, machine)
                && !build_queue_blocked(sample)
                // Windows only reports queue pressure. On macOS, old daemons
                // and failed readings both leave memory recovery unconfirmed.
                && sample
                    .active_memory_pressure
                    .map_or(machine.os == Os::Windows.as_str(), |active| !active)
        }
    };
    Ok(tail_since(&samples, healthy)
        .is_some_and(|since| latest.at.seconds_since(since) >= HOLD_SECONDS))
}

/// When a stall-priority ticket has waited [`STALL_SHED_SECONDS`] with no free build slot on
/// `machine`, orders `machine` to shed the newest claimed build ticket that cannot land under
/// the current freeze or hold and records the shed on the waiting ticket.
fn shed_for_stall(
    conn: &mut Connection,
    machine: &rows::Machine,
    samples: &[MachineSnapshot],
    latest: &MachineSnapshot,
    now: Timestamp,
) -> Result<()> {
    let Some(waiting_id) = latest.next_ticket.as_ref() else {
        return Ok(());
    };
    if !starts_held_at_limit(latest) {
        return Ok(());
    }
    let Some(waiting) = tickets::load(conn, waiting_id.as_str())? else {
        return Ok(());
    };
    // The last machine snapshot may predate a verifier's latest results.
    if waiting.status != Status::Open
        || !is_stall_priority(conn, &waiting, now)?
        || super::incidents::parked(conn, &waiting, now)?
    {
        return Ok(());
    }
    let nightly_audit = waiting.metadata.contains_key("nightly_audit");
    if nightly_audit && !ignite_store::hub::audits::nightly::is_urgent(conn, &waiting.id, now)? {
        return Ok(());
    }
    let waited = tail_since(samples, |sample| {
        sample.next_ticket.as_ref() == Some(waiting_id) && starts_held_at_limit(sample)
    })
    .map(|since| latest.at.seconds_since(since));
    if !nightly_audit && waited.is_none_or(|w| w < STALL_SHED_SECONDS) {
        return Ok(());
    }
    let waited = waited.unwrap_or(0.0);
    let Some(candidate) = stall_shed_candidate(conn, &machine.id, now)? else {
        return Ok(());
    };
    if let Some(previous) = shed::stall_shed(conn, &machine.id)?
        && previous.waiting == *waiting_id
        && previous.victim == candidate.victim
        && now.seconds_since(previous.at) < STALL_SHED_SECONDS
    {
        return Ok(());
    }
    let target = candidate.held_count.saturating_sub(1);
    let order = ShedOrder {
        machine: machine.name.clone(),
        to: Some(target),
        by: format!("ignite-upkeep for {waiting_id}"),
    };
    shed::order(conn, &machine.id, &order)?;
    shed::record_stall_shed(
        conn,
        &machine.id,
        &shed::StallShed {
            waiting: waiting_id.clone(),
            victim: candidate.victim.clone(),
            at: now,
        },
    )?;
    let minutes = waited / 60.0;
    let comment = format!(
        "Ordered {} to shed {} (bringing held build tickets from {} to {}) after {} waited \
         {minutes:.0} minutes for a build slot with no reserved slot free.",
        machine.name, candidate.victim, candidate.held_count, target, waiting_id
    );
    batch::apply_automatic(
        conn,
        &BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Comment {
                id: waiting_id.to_string(),
                text: comment,
            }],
        },
        UPKEEP.actor,
        "",
        now,
    )?;
    Ok(())
}

fn samples(conn: &Connection, machine: &str, now: Timestamp) -> Result<Vec<MachineSnapshot>> {
    machine_snapshots::between(
        conn,
        machine,
        now.plus_seconds(-HOLD_SECONDS - 2.0 * SAMPLE_GAP_SECONDS),
        now,
    )
}

fn fresh_latest(samples: &[MachineSnapshot], now: Timestamp) -> Option<&MachineSnapshot> {
    samples
        .last()
        .filter(|sample| now.seconds_since(sample.at) <= SAMPLE_GAP_SECONDS)
}

/// The first sample in the uninterrupted run at the end of the history.
fn tail_since(
    samples: &[MachineSnapshot],
    matches: impl Fn(&MachineSnapshot) -> bool,
) -> Option<Timestamp> {
    let mut since = samples.last().filter(|sample| matches(sample))?.at;
    for sample in samples.iter().rev().skip(1) {
        if since.seconds_since(sample.at) > SAMPLE_GAP_SECONDS || !matches(sample) {
            break;
        }
        since = sample.at;
    }
    Some(since)
}

fn intentionally_stopped(sample: &MachineSnapshot) -> bool {
    matches!(
        sample.start_block,
        Some(StartBlock::Emergency | StartBlock::Paused | StartBlock::Draining)
    )
}

fn dispatch_observable(sample: &MachineSnapshot) -> bool {
    // A justiciar bypasses admission limits and says little about whether ordinary
    // work can start. Older hubs recorded its disk target as zero.
    let justiciar_next = sample
        .next_ticket
        .as_ref()
        .is_some_and(|id| id.as_str().starts_with('J') || sample.next_ticket_disk_gib == Some(0));
    // Idle workers are expected when all eligible work is waiting for a build ticket to finish.
    let at_build_limit = sample.start_block == Some(StartBlock::Pacing)
        && sample
            .start_reason
            .as_deref()
            .is_some_and(|reason| reason.contains(BUILD_LIMIT_WAIT));
    !(intentionally_stopped(sample) || justiciar_next || at_build_limit)
}

fn idle_with_work(sample: &MachineSnapshot) -> bool {
    sample.idle_workers > 0 && sample.ready_tickets > 0
}

fn idle_dispatch_observable(sample: &MachineSnapshot) -> bool {
    // The queue counts eligible build tickets even while other trees hold every build slot.
    // Disk upkeep can still use these samples to detect a failed cleanup.
    let build_slots_held = sample.start_block == Some(StartBlock::Trees)
        && sample
            .start_reason
            .as_deref()
            .is_some_and(|reason| reason.contains(BUILD_SLOT_WAIT));
    // Running workers have filled the machine's core admission budget, so the scheduler is
    // deliberately waiting for one to finish before starting another ordinary ticket.
    // When no worker is running, a core block still indicates a dispatch stall.
    let cores_full = sample.start_block == Some(StartBlock::Cores) && sample.working_workers > 0;
    // While a check fails the same way for several workers, the daemon deliberately starts only
    // tickets that hold master back, and the ready count still includes every other ticket. The
    // regression ticket for that check is the handler; the hold ends when the check passes,
    // `green` moves, or the hold lapses.
    let shared_failure = sample.start_block == Some(StartBlock::SharedFailure);
    // The ready count includes tickets whose providers the daemon does not offer yet, as for a
    // few minutes after every restart. A provider on a CLI hold files its own report.
    let provider_wait = sample.start_block == Some(StartBlock::Workers)
        && sample
            .start_reason
            .as_deref()
            .is_some_and(|reason| reason.contains(PROVIDER_WAIT));
    // Adaptive dispatch pauses new build starts for a resource pool while its pending builds
    // drain below the target window; ordinary build tickets remain counted as ready until then.
    let resource_drain = sample.start_block == Some(StartBlock::Pacing)
        && sample
            .start_reason
            .as_deref()
            .is_some_and(|reason| reason.contains(RESOURCE_DRAIN_WAIT));
    dispatch_observable(sample)
        && !build_slots_held
        && !cores_full
        && !shared_failure
        && !provider_wait
        && !resource_drain
}

fn disk_blocked(sample: &MachineSnapshot) -> bool {
    sample.start_block == Some(StartBlock::Disk)
}

fn enough_to_reclaim(sample: &MachineSnapshot) -> bool {
    if !disk_blocked(sample) {
        return false;
    }
    let Some((free, needed)) = sample.free_disk_gib.zip(sample.next_ticket_disk_gib) else {
        return false;
    };
    sample.reclaimable.is_some_and(|disk| {
        let age = sample.at.seconds_since(disk.measured_at);
        (0.0..=RECLAIMABLE_MAX_AGE_SECONDS).contains(&age)
            && free < needed
            && disk.bytes >= needed.saturating_sub(free).saturating_mul(BYTES_PER_GIB)
    })
}

fn disk_short(sample: &MachineSnapshot) -> bool {
    dispatch_observable(sample)
        && sample.ready_tickets > 0
        && sample.free_disk_gib.is_some_and(|free| {
            sample
                .next_ticket_disk_gib
                .map_or(free <= LOW_DISK_GIB, |needed| {
                    disk_blocked(sample) && free < needed
                })
        })
}

fn cores(machine: &rows::Machine) -> u64 {
    u64::try_from(machine.cores).unwrap_or_default().max(1)
}

fn build_queue_blocked(sample: &MachineSnapshot) -> bool {
    // The oldest command can wait for cores even when the sum of queued cores fits the host.
    // A backlog holds every ordinary start, so it counts whatever else the reason lists.
    // The recovery wait holds only build tickets and restarts after any 30 s core wait,
    // which is routine while the build tickets already running keep the cores busy. When
    // the build-ticket limit or the build slots already hold the next start, the recovery
    // wait changes nothing, and a host that stays at its limit is busy, not oversubscribed.
    let Some(reason) = sample.start_reason.as_deref() else {
        return false;
    };
    let backlog =
        reason.contains(BUILD_QUEUE_WAIT) || reason.starts_with("Ticket commands have waited ");
    let recovering = reason.contains(BUILD_QUEUE_RECOVERY_WAIT) && !starts_held_at_limit(sample);
    sample.start_block == Some(StartBlock::Pacing) && (backlog || recovering)
}

/// Whether the build-ticket limit or the build slots already hold the next start, so start
/// pacing is already doing all it can: the tickets running drain the queue as they finish.
fn starts_held_at_limit(sample: &MachineSnapshot) -> bool {
    matches!(
        sample.start_block,
        Some(StartBlock::Pacing | StartBlock::Trees)
    ) && sample
        .start_reason
        .as_deref()
        .is_some_and(|reason| reason.contains(BUILD_LIMIT_WAIT) || reason.contains(BUILD_SLOT_WAIT))
}

fn queue_over_cores(sample: &MachineSnapshot, machine: &rows::Machine) -> bool {
    // The queue sums the commands of tickets already running. While the build-ticket limit or
    // the build slots hold every new start, a queue longer than the host's cores is those
    // tickets taking turns for cores, and only CPU readings and memory pressure can show the
    // host itself overloaded.
    sample.queued_cores > cores(machine) && !starts_held_at_limit(sample)
}

fn over_limit(sample: &MachineSnapshot, machine: &rows::Machine) -> bool {
    !intentionally_stopped(sample)
        && (queue_over_cores(sample, machine)
            || sample.active_memory_pressure == Some(true)
            || build_queue_blocked(sample))
}

fn report(
    conn: &mut Connection,
    machine: &rows::Machine,
    invariant: Invariant,
    since: Timestamp,
    sample: &MachineSnapshot,
    cleanup: Option<Timestamp>,
    now: Timestamp,
) -> Result<Filed> {
    use std::fmt::Write as _;

    let minutes = sample.at.seconds_since(since) / 60.0;
    let condition = match invariant {
        Invariant::Idle => "Idle workers and eligible tickets were both present".to_owned(),
        Invariant::Disk => match (cleanup, sample.next_ticket_disk_gib) {
            (Some(_), Some(_)) => "Disk blocked starts".to_owned(),
            (Some(_), None) => {
                format!("Work was waiting and free disk stayed at or below {LOW_DISK_GIB} GiB")
            }
            (None, _) => "Disk blocked starts while enough disk could be reclaimed".to_owned(),
        },
        Invariant::Pressure => format!(
            "The build queue blocked starts, queued cores exceeded the host's {} cores, or \
             macOS reported active memory pressure",
            cores(machine)
        ),
    };
    let mut body = format!(
        "{condition} on {} for {minutes:.0} minutes. The latest snapshot was taken at {}.\n\n",
        machine.name, sample.at
    );
    if matches!(invariant, Invariant::Disk)
        && let Some(at) = cleanup
    {
        let _ = writeln!(
            body,
            "Free space was still below the required level after cleanup at {at}.\n"
        );
    }
    for (label, value) in sample.readings() {
        let _ = writeln!(body, "- {label}: {value}");
    }
    if matches!(invariant, Invariant::Pressure) {
        let pressure = match sample.active_memory_pressure {
            Some(true) => "active",
            Some(false) => "normal",
            None => "unknown",
        };
        let _ = writeln!(body, "- OS memory pressure: {pressure}");
    }
    let _ = write!(
        body,
        "\n{} Read `ignite guide justiciar` first, then identify and record the root cause of          the handler's failure as well as restoring service.",
        invariant.handler()
    );
    justiciar::file_resource_stall(
        conn,
        &format!("resource:{}@{}", invariant.name(), machine.id),
        sample.at.millis().div_euclid(SIGHTING_MILLIS).to_string(),
        format!("{} on {}", invariant.title(), machine.name),
        body,
        now,
    )
}

#[test]
fn one_overdue_native_family_creates_one_host_repair_until_recovered() {
    use ignite_core::tipround::{native::Schedule, shared::Policy};
    use ignite_store::hub::{candidate_round, open_in_memory};
    let mut conn = open_in_memory().unwrap();
    let mut policy = Policy::default();
    policy.candidate.enabled = true;
    let now = Timestamp::EPOCH;
    candidate_round::publish_schedules(
        &conn,
        &policy,
        &[Schedule {
            cloud: false,
            family: "ios".into(),
            platform: Os::Macos,
            host: None,
            hours: 6,
        }],
        now,
    )
    .unwrap();
    assert!(
        file(&mut conn, now.plus_seconds(86399.0))
            .unwrap()
            .is_empty()
    );
    let first = file(&mut conn, now.plus_seconds(86400.0)).unwrap();
    let later = file(&mut conn, now.plus_seconds(172_800.0)).unwrap();
    assert_eq!(first[0].ticket, later[0].ticket);
    assert_eq!(later[0].change, super::filing::Change::Unchanged);
    candidate_round::publish(&conn, &Policy::default()).unwrap();
    assert!(
        file(&mut conn, now.plus_seconds(172_801.0))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn owed_coverage_waits_for_the_catch_up_and_files_one_ticket_per_platform() {
    use ignite_core::ids::Commit;
    use ignite_core::tipround::{PlatformVerification, TipCoverageUpdate};
    use ignite_store::hub::{open_in_memory, tip_coverage};
    use rusqlite::params;

    let mut conn = open_in_memory().unwrap();
    let now = Timestamp::EPOCH;
    conn.execute(
        "INSERT INTO machines (id, name, os, cores, memory_mb, families, version, last_seen)
         VALUES ('m-linux', 'cygnus', 'linux', 16, 65536, '[]', 'v1', ?1)",
        params![now.to_string()],
    )
    .unwrap();
    let since = Commit::new("aaaa000").unwrap();
    let last_good = Commit::new("9999000").unwrap();
    let late = now.plus_seconds(12.0 * 3_600.0);
    let owed = |families: &[(&str, Timestamp)]| PlatformVerification {
        through: since.clone(),
        deferred: Some(DeferredPlatform {
            since: since.clone(),
            last_good: last_good.clone(),
            families: families.iter().map(|(f, _)| (*f).to_owned()).collect(),
            owed_since: families
                .iter()
                .map(|(f, t)| ((*f).to_owned(), *t))
                .collect(),
            swept: std::collections::BTreeMap::new(),
        }),
    };
    let initial = owed(&[("client-test", now), ("pyre", now), ("counts", late)]);
    let set = |conn: &mut Connection, expected, replacement, at| {
        let update = TipCoverageUpdate {
            platform: Os::Linux,
            checks_deferred: true,
            expected,
            replacement,
        };
        assert!(tip_coverage::update(conn, &update, at).unwrap());
    };
    set(&mut conn, None, initial.clone(), now);

    // Past the daemon's own 24-hour catch-up, but not past the escalation: no ticket.
    let before = now.plus_seconds(OWED_ESCALATE_S - 1.0);
    assert!(
        file(&mut conn, now.plus_seconds(25.0 * 3_600.0))
            .unwrap()
            .is_empty()
    );
    assert!(file(&mut conn, before).unwrap().is_empty());

    // Two families cross the escalation together: one ticket for the platform names both.
    let at = now.plus_seconds(OWED_ESCALATE_S);
    let first = file(&mut conn, at).unwrap();
    assert_eq!(first.len(), 1);
    let ticket = tickets::get(&conn, &first[0].ticket, false, false, at)
        .unwrap()
        .unwrap()
        .ticket;
    assert!(ticket.title.contains("linux"));
    assert!(ticket.body.contains("`client-test`") && ticket.body.contains("`pyre`"));
    assert!(!ticket.body.contains("`counts`"));
    assert!(!owed_coverage_cleared(&conn, Os::Linux, at).unwrap());

    // A third family crossing later keeps the same ticket.
    let later = late.plus_seconds(OWED_ESCALATE_S);
    let second = file(&mut conn, later).unwrap();
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].ticket, first[0].ticket);

    // Once only a recently owed family remains, the platform counts as caught up.
    set(&mut conn, Some(initial), owed(&[("counts", later)]), later);
    assert!(owed_coverage_cleared(&conn, Os::Linux, later).unwrap());
    assert_eq!(
        parse_owed_coverage("owed-coverage/linux/pyre"),
        Some(Os::Linux)
    );
    owed_linux_coverage_goes_to_the_eligible_verifier();
}

/// With a Mac active, the owed Linux ticket is pinned to the canonical Linux verifier. An
/// unsupported family, an offline verifier or no canonical host leaves it dispatchable, and a
/// repeated sighting keeps the same ticket and pin.
#[cfg(test)]
fn owed_linux_coverage_goes_to_the_eligible_verifier() {
    use ignite_core::ids::Commit;
    use ignite_core::tipround::{PlatformVerification, TipCoverageUpdate};
    use ignite_store::hub::{open_in_memory, tip_coverage};
    use rusqlite::params;

    let now = Timestamp::EPOCH;
    let at = now.plus_seconds(OWED_ESCALATE_S);
    let pin = |conn: &Connection, id: &str| -> Vec<String> {
        let ticket = tickets::get(conn, id, false, false, at)
            .unwrap()
            .unwrap()
            .ticket;
        ticket
            .labels
            .into_iter()
            .filter(|l| l.starts_with("machine:"))
            .collect()
    };
    let scenario = |canonical: bool, runs: &str, linux_seen: Timestamp| {
        let mut conn = open_in_memory().unwrap();
        for (id, name, os, families, seen) in [
            ("m-mac", "jarvis", "macos", "[]", at),
            ("m-linux", "cygnus", "linux", runs, linux_seen),
        ] {
            conn.execute(
                "INSERT INTO machines (id, name, os, cores, memory_mb, families, version, last_seen)
                 VALUES (?1, ?2, ?3, 16, 65536, ?4, 'v1', ?5)",
                params![id, name, os, families, seen.to_string()],
            )
            .unwrap();
        }
        if canonical {
            candidate_round::publish(
                &conn,
                &ignite_core::tipround::shared::Policy {
                    candidate: ignite_core::config::Candidate {
                        enabled: true,
                        canonical_hosts: [(Os::Linux, "cygnus".into())].into(),
                        ..Default::default()
                    },
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let since = Commit::new("aaaa000").unwrap();
        let update = TipCoverageUpdate {
            platform: Os::Linux,
            checks_deferred: true,
            expected: None,
            replacement: PlatformVerification {
                through: since.clone(),
                deferred: Some(DeferredPlatform {
                    since,
                    last_good: Commit::new("9999000").unwrap(),
                    families: ["pyre".to_owned()].into(),
                    owed_since: [("pyre".to_owned(), now)].into(),
                    swept: std::collections::BTreeMap::new(),
                }),
            },
        };
        assert!(tip_coverage::update(&mut conn, &update, now).unwrap());
        let filed = file(&mut conn, at).unwrap();
        assert_eq!(filed.len(), 1);
        let labels = pin(&conn, &filed[0].ticket);
        let again = file(&mut conn, at).unwrap();
        assert_eq!(again[0].ticket, filed[0].ticket);
        assert_eq!(pin(&conn, &again[0].ticket), labels);
        labels
    };
    assert_eq!(scenario(true, "[]", at), ["machine:cygnus"]);
    assert_eq!(scenario(true, "[\"pyre\"]", at), ["machine:cygnus"]);
    assert!(scenario(true, "[\"counts\"]", at).is_empty());
    assert!(scenario(true, "[]", now).is_empty());
    assert!(scenario(false, "[]", at).is_empty());
}
