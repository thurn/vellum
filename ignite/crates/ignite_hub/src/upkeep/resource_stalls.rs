//! Escalate sustained symptoms of stalled dispatch, disk cleanup, or start pacing.

use ignite_core::capacity::BYTES_PER_GIB;
use ignite_core::config::Os;
use ignite_core::dispatch_pressure::{
    BUILD_LIMIT_WAIT, BUILD_QUEUE_RECOVERY_WAIT, BUILD_QUEUE_WAIT, BUILD_RAMP_WAIT,
    BUILD_SLOT_WAIT, RESOURCE_DRAIN_WAIT,
};
use ignite_core::ids::TicketId;
use ignite_core::protocol::hub::shed::ShedOrder;
use ignite_core::protocol::machine_state::{MachineSnapshot, PROVIDER_WAIT, StartBlock};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status};
use ignite_core::shares::priority_band;
use ignite_core::time::Timestamp;
use ignite_core::tipround::format_age;
use ignite_core::tipround::native::STALL_GRACE_S;
use ignite_store::Result;
use ignite_store::hub::train::repairs;
use ignite_store::hub::{batch, fleet, fleet_settings, machine_snapshots, rows, shed, tickets};
use rusqlite::Connection;

use super::clearing::HOLD_SECONDS;
use super::filing::{Filed, UPKEEP};
use super::justiciar;
use crate::routes::dispatch::{ShedRight, stall_shed_candidates, stall_shed_right};

const IDLE_SECONDS: f64 = 10.0 * 60.0;
const DISK_SECONDS: f64 = 15.0 * 60.0;
const PRESSURE_SECONDS: f64 = 30.0 * 60.0;
/// How long a stall-priority ticket may wait with no free build slot before upkeep sheds a held
/// build ticket that cannot land under the current freeze or hold.
const STALL_SHED_SECONDS: f64 = 15.0 * 60.0;
/// The same wait for a repair the active release train waits for. Its repair window can be only
/// 30 minutes long, and on 2026-12-23 the repair of train 34 waited 18.7 of them for a slot.
const TRAIN_SHED_SECONDS: f64 = 2.0 * 60.0;
/// How long one shed for a train's repair has to free a slot before upkeep orders another on any
/// machine. On 2026-12-23 the repair was claimed 2 minutes 12 seconds after the order.
const TRAIN_SHED_RETRY_SECONDS: f64 = 3.0 * 60.0;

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

pub(super) fn file(conn: &mut Connection, now: Timestamp) -> Result<Vec<Filed>> {
    let mut filed = Vec::new();
    file_native_sweeps(conn, &mut filed, now)?;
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
    filed.extend(super::regressions::native::reconcile(conn, now)?);
    Ok(filed)
}

/// Files a stall ticket for each native sweep past its repair deadline, saying why its latest
/// attempt did not finish and whether its host is online.
fn file_native_sweeps(conn: &mut Connection, filed: &mut Vec<Filed>, now: Timestamp) -> Result<()> {
    let rows = ignite_store::hub::tip_coverage::native::active(conn)?;
    super::native_rescue::withdraw(conn, &rows, now)?;
    for row in rows {
        if !row.repair(now) {
            continue;
        }
        let rescue = match super::native_rescue::offer(conn, &row, now)? {
            Some(id) => format!(
                " No fleet machine of the platform is active, so {id} offers the sweep to the cloud."
            ),
            None => String::new(),
        };
        if row.schedule.cloud && !ignite_store::hub::audits::nightly::cloud_available(conn, now)? {
            continue;
        }
        let family = &row.schedule.family;
        let platform = row.schedule.platform.as_str();
        let subject = format!("{NATIVE_SWEEP_PREFIX}{platform}/{family}");
        // The deadline stays the same until the sweep passes, so a ticket a worker closes on a
        // fix that did not work is filed again once the fix has had a turn and two hours.
        let Some(evidence) = justiciar::lasting_stall_evidence(
            conn,
            &subject,
            &row.due.millis().to_string(),
            STALL_GRACE_S,
            now,
        )?
        else {
            continue;
        };
        let host = row.schedule.host.as_deref();
        let online = match host {
            Some(name) => fleet_settings::host_active(conn, name, now)?,
            None => false,
        };
        let host = host.unwrap_or("no eligible host");
        let age = format_age(row.overdue(now));
        let why = row.why_unfinished(now);
        let task = if online {
            format!(
                "The host {host} is online, so find out why the sweep cannot finish there, fix \
                 that, and keep this ticket open until a full sweep passes on master. Closing \
                 it on a fix alone does not end it: if the sweep is still overdue a turn and \
                 two hours after the close, Ignite reopens it."
            )
        } else {
            "Restore the host or its capacity and verify a full sweep on master. If the \
             required platform remains offline, record an explicit operator waiver before \
             closing this ticket."
                .to_owned()
        };
        filed.push(justiciar::file_resource_stall(
            conn,
            &subject,
            evidence,
            format!("Restore {family} coverage on {platform}"),
            format!(
                "The scheduled checks of `{family}` on {platform} are {age} overdue. The assigned host is {host}. {} of {} checks have a verdict. The last report was {}. {why}\n\n{task}{rescue}",
                row.answered(),
                row.total,
                row.failure.as_deref().unwrap_or("unavailable")
            ),
            now,
        )?);
    }
    Ok(())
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

/// Whether `ticket` repairs a release train that still waits for it.
fn repairs_active_train(
    conn: &Connection,
    ticket: &ignite_core::protocol::tickets::Ticket,
) -> Result<bool> {
    Ok(ticket.labels.iter().any(|label| label == repairs::LABEL)
        && matches!(
            repairs::target(conn, &ticket.id)?,
            repairs::Target::Active(_)
        ))
}

/// Whether some machine was ordered to shed for `waiting` within
/// [`TRAIN_SHED_RETRY_SECONDS`]. Every machine sees the same waiting ticket, and one slot is
/// enough for it.
fn shed_ordered(conn: &Connection, waiting: &TicketId, now: Timestamp) -> Result<bool> {
    for machine in fleet::machines(conn)? {
        if shed::stall_shed(conn, &machine.id)?.is_some_and(|last| {
            last.waiting == *waiting && now.seconds_since(last.at) < TRAIN_SHED_RETRY_SECONDS
        }) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// When a ticket with a [`stall_shed_right`] has waited [`STALL_SHED_SECONDS`] with no free
/// build slot on `machine`, orders `machine` to shed the newest claimed build ticket that cannot
/// land under the current freeze or hold and that the right reaches, and records the shed on
/// the waiting ticket. The active release train's repair waits only [`TRAIN_SHED_SECONDS`],
/// takes back no P0 ticket, and asks one machine at a time.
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
    if waiting.status != Status::Open || super::incidents::parked(conn, &waiting, now)? {
        return Ok(());
    }
    let Some(right) = stall_shed_right(conn, &waiting, now)? else {
        return Ok(());
    };
    let nightly_audit = waiting.metadata.contains_key("nightly_audit");
    if nightly_audit && !ignite_store::hub::audits::nightly::is_urgent(conn, &waiting.id, now)? {
        return Ok(());
    }
    let waited = tail_since(samples, |sample| {
        sample.next_ticket.as_ref() == Some(waiting_id) && starts_held_at_limit(sample)
    })
    .map(|since| now.seconds_since(since));
    let train = repairs_active_train(conn, &waiting)?;
    let patience = if train {
        TRAIN_SHED_SECONDS
    } else {
        STALL_SHED_SECONDS
    };
    if !nightly_audit && waited.is_none_or(|w| w < patience) {
        return Ok(());
    }
    let waited = waited.unwrap_or(0.0);
    if train && shed_ordered(conn, waiting_id, now)? {
        return Ok(());
    }
    let keep_p0 = train || right == ShedRight::BelowP0;
    // A P0 ticket or an emergency takes back even an hour's work on a P1 ticket.
    let spare_seasoned_p1 =
        right != ShedRight::AnyPriority && priority_band(waiting.local_allocation()) > 0;
    let Some(candidates) =
        stall_shed_candidates(conn, &machine.id, keep_p0, spare_seasoned_p1, now)?
    else {
        return Ok(());
    };
    let victim = &candidates.victims[0];
    if !train
        && let Some(previous) = shed::stall_shed(conn, &machine.id)?
        && previous.waiting == *waiting_id
        && previous.victim == *victim
        && now.seconds_since(previous.at) < STALL_SHED_SECONDS
    {
        return Ok(());
    }
    let target = candidates.held_count.saturating_sub(1);
    let order = ShedOrder {
        machine: machine.name.clone(),
        to: Some(target),
        by: format!("ignite-upkeep for {waiting_id}"),
        only: candidates.victims.clone(),
        spare_seasoned_p1,
    };
    shed::order(conn, &machine.id, &order)?;
    shed::record_stall_shed(
        conn,
        &machine.id,
        &shed::StallShed {
            waiting: waiting_id.clone(),
            victim: victim.clone(),
            at: now,
        },
    )?;
    let minutes = waited / 60.0;
    let comment = format!(
        "Ordered {} to shed {victim}, or the next newest it may take back if that one is landing \
         by then (bringing held build tickets from {} to {target}), after {waiting_id} waited \
         {minutes:.0} minutes for a build slot with no reserved slot free.",
        machine.name, candidates.held_count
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
    // the build checks pass at a newer `staging` tip, or the hold lapses.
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
    // Once three build tickets are held, dispatch hands out one more every 150 s, so a queue of
    // several ready build tickets keeps workers idle for minutes while tickets still start. Each
    // wait lasts at most 150 s and ends with a handoff; a ticket that still does not start shows
    // another reason, which counts. On 2026-12-19 jarvis started six tickets in eleven minutes
    // through this ramp and was reported as stalled.
    let build_ramp = sample.start_block == Some(StartBlock::Pacing)
        && sample
            .start_reason
            .as_deref()
            .is_some_and(|reason| reason.contains(BUILD_RAMP_WAIT));
    dispatch_observable(sample)
        && !build_slots_held
        && !cores_full
        && !shared_failure
        && !provider_wait
        && !resource_drain
        && !build_ramp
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
            reserved: false,
            family: "ios".into(),
            platform: Os::Macos,
            host: None,
            hours: 6,
            cpu_minutes: None,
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

#[cfg(test)]
#[path = "resource_stalls_native_tests.rs"]
mod native_tests;
