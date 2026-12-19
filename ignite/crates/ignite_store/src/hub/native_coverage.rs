//! The current policy assigns each native sweep to one host. Only the owner
//! of the latest attempt on the pinned master can report coverage for it.

use crate::hub::audits::nightly::NIGHT_S;
use crate::{Result, StoreError};
use ignite_core::ids::MachineId;
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{Coverage, Reply, Request, Schedule};
use rusqlite::{Connection, TransactionBehavior, params};

#[path = "native_repairs.rs"]
mod native_repairs;
pub use native_repairs::{Repair, hasten, repairs, save_repairs};

pub fn active(conn: &Connection) -> Result<Vec<Coverage>> {
    // A dashboard may be reading a snapshot taken by an older hub.
    if !conn.table_exists(None, "native_coverage")? {
        return Ok(Vec::new());
    }
    let mut read = conn.prepare_cached(
        "SELECT snapshot FROM native_coverage WHERE active=1 ORDER BY family,platform",
    )?;
    let mut rows = Vec::new();
    for text in read.query_map([], |row| row.get::<_, String>(0))? {
        rows.push(serde_json::from_str(&text?).map_err(|e| StoreError::Invalid(e.to_string()))?);
    }
    Ok(rows)
}

pub(super) fn save(conn: &Connection, row: &Coverage) -> Result<()> {
    let json = serde_json::to_string(row).map_err(|e| StoreError::Invalid(e.to_string()))?;
    conn.execute(
        "INSERT INTO native_coverage(family,platform,active,snapshot) VALUES (?1,?2,1,?3)
        ON CONFLICT(family,platform) DO UPDATE SET active=1,snapshot=excluded.snapshot",
        params![row.schedule.family, row.schedule.platform.as_str(), json],
    )?;
    Ok(())
}

/// Publish in the same transaction as the candidate policy. Do not reset a
/// due date, an assignment or a partially verified prefix on each landing.
pub(crate) fn publish(conn: &Connection, schedules: &[Schedule], now: Timestamp) -> Result<()> {
    let prior = active(conn)?;
    if prior.len() == schedules.len() && prior.iter().all(|c| schedules.contains(&c.schedule)) {
        return Ok(());
    }
    conn.execute("UPDATE native_coverage SET active=0 WHERE active=1", [])?;
    let added: Vec<&Schedule> = schedules
        .iter()
        .filter(|s| !prior.iter().any(|r| r.schedule.same_sweep(s)))
        .collect();
    for schedule in schedules {
        // A changed CPU share keeps the sweep's progress and deadline.
        let row = prior
            .iter()
            .find(|r| r.schedule.same_sweep(schedule))
            .map_or_else(
                || {
                    let mut row = Coverage::new(schedule.clone(), now);
                    row.due = staggered(&added, schedule, now);
                    row.next_try = row.due;
                    row
                },
                |row| Coverage {
                    schedule: schedule.clone(),
                    ..row.clone()
                },
            );
        save(conn, &row)?;
    }
    Ok(())
}

/// Daily sweeps that one host gains together would otherwise all fall due at
/// once and queue behind each other. Spread them evenly over the next day, in
/// the order of the schedules. Each keeps its time of day after it passes.
fn staggered(added: &[&Schedule], schedule: &Schedule, now: Timestamp) -> Timestamp {
    let daily = |s: &Schedule| s.hours == 24 && !s.cloud && s.host == schedule.host;
    if !daily(schedule) {
        return now;
    }
    let peers: Vec<_> = added.iter().filter(|s| daily(s)).collect();
    let index = peers.iter().position(|s| **s == schedule).unwrap_or(0);
    now.plus_seconds(86_400.0 * index as f64 / peers.len().max(1) as f64)
}

pub fn apply(
    conn: &mut Connection,
    writer: &MachineId,
    request: &Request,
    now: Timestamp,
) -> Result<Reply> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let machine = crate::hub::fleet::machines(&tx)?
        .into_iter()
        .find(|row| row.id == writer.as_str())
        .ok_or_else(|| StoreError::Rejected("unregistered native verifier".into()))?;
    let owned = active(&tx)?.into_iter().filter(|r| {
        !r.schedule.cloud
            && r.schedule.platform.as_str() == machine.os
            && r.schedule
                .host
                .as_ref()
                .is_some_and(|h| h.eq_ignore_ascii_case(&machine.name))
    });
    let reply = dispatch(&tx, owned, request, now, None)?;
    tx.commit()?;
    Ok(reply)
}

/// Called by the authenticated nightly job dispatcher in its assignment
/// transaction. No daemon may take a cloud lease through the host route.
pub fn claim_cloud(
    conn: &Connection,
    family: &str,
    master: &ignite_core::ids::Commit,
    expires: Timestamp,
    now: Timestamp,
) -> Result<Option<Coverage>> {
    let night_start = expires.plus_seconds(-NIGHT_S);
    let owned = active(conn)?
        .into_iter()
        .filter(|r| r.schedule.cloud && r.schedule.family == family)
        .map(|mut row| {
            // An older hub scheduled the next run 24 hours after a pass.
            // Bring that deadline forward without moving a retry or a lease.
            if row.schedule.hours == 24
                && row.passed_at.is_some_and(|at| at < night_start)
                && row.due > night_start
                && row.next_try == row.due
            {
                row.due = night_start;
                row.next_try = night_start;
            }
            row
        });
    Ok(dispatch(
        conn,
        owned,
        &Request::Claim {
            master: master.clone(),
            yielding: None,
        },
        now,
        Some(expires),
    )?
    .job)
}

/// Leases an overdue host sweep of `family` on `platform` to a cloud session until `expires`,
/// for a rescue ticket that the hub files while no fleet machine of the platform is active.
/// Only a sweep that is overdue enough to need repair is offered, so the cloud never takes a
/// host's sweep that its host can still run in time. The lease blocks the host's own claim
/// until it ends or the session reports, and the host's report of an older attempt is refused.
pub fn claim_rescue(
    conn: &Connection,
    family: &str,
    platform: ignite_core::config::Os,
    master: &ignite_core::ids::Commit,
    expires: Timestamp,
    now: Timestamp,
) -> Result<Option<Coverage>> {
    let owned = active(conn)?.into_iter().filter(|r| {
        !r.schedule.cloud
            && r.schedule.family == family
            && r.schedule.platform == platform
            && r.repair(now)
    });
    Ok(dispatch(
        conn,
        owned,
        &Request::Claim {
            master: master.clone(),
            yielding: None,
        },
        now,
        Some(expires),
    )?
    .job)
}

/// The nightly dispatcher checks the work token and the clean checkout
/// before it commits the report with the rest of the job's evidence.
pub fn report_cloud(conn: &Connection, request: &Request, now: Timestamp) -> Result<()> {
    report_leased(conn, |r| r.schedule.cloud, request, now)
}

/// Records a cloud session's report on the sweep it was leased, `schedule`, which is a cloud
/// schedule for a nightly matrix and a host's schedule for a rescue. The report must still name
/// the lease's attempt and pin.
pub fn report_lease(
    conn: &Connection,
    schedule: &Schedule,
    request: &Request,
    now: Timestamp,
) -> Result<()> {
    report_leased(conn, |r| r.schedule.same_sweep(schedule), request, now)
}

fn report_leased(
    conn: &Connection,
    leased: impl Fn(&Coverage) -> bool,
    request: &Request,
    now: Timestamp,
) -> Result<()> {
    if !matches!(request, Request::Report { .. }) {
        return Err(StoreError::Rejected(
            "expected a cloud coverage report".into(),
        ));
    }
    let owned = active(conn)?.into_iter().filter(|r| leased(r));
    dispatch(conn, owned, request, now, None)?;
    Ok(())
}

fn next_due(row: &Coverage, now: Timestamp) -> Timestamp {
    if row.schedule.hours != 24 {
        return now.plus_seconds(f64::from(row.schedule.hours) * 3600.);
    }
    if row.schedule.cloud {
        // The lease ends when this allocation closes. The next allocation
        // supplies its own opening if the civil clock changes overnight.
        return row.next_try.plus_seconds(86_400. - NIGHT_S);
    }
    // Skip whole missed days and keep the original time of day.
    let days = (now.millis() - row.due.millis()).div_euclid(86_400_000) + 1;
    Timestamp::from_millis(row.due.millis() + days * 86_400_000)
}

fn dispatch(
    conn: &Connection,
    owned: impl Iterator<Item = Coverage>,
    request: &Request,
    now: Timestamp,
    night_end: Option<Timestamp>,
) -> Result<Reply> {
    match request {
        Request::Claim { master, yielding } => {
            return claim(conn, owned, master, yielding.as_deref(), now, night_end);
        }
        Request::Report { .. } => accept(conn, owned, request, now)?,
    }
    Ok(Reply::default())
}

fn accept(
    conn: &Connection,
    mut owned: impl Iterator<Item = Coverage>,
    request: &Request,
    now: Timestamp,
) -> Result<()> {
    let Request::Report {
        family,
        platform,
        target,
        attempt,
        passed,
        total,
        failed,
        failures,
        incomplete,
        missing_manifest,
        stopped,
    } = request
    else {
        unreachable!("only reports reach acceptance");
    };
    let mut row = owned
        .find(|r| {
            r.schedule.family == *family
                && r.schedule.platform == *platform
                && r.attempt != 0
                && r.attempt == *attempt
                && r.target.as_ref() == Some(target)
        })
        .ok_or_else(|| StoreError::Rejected("the native sweep was replaced or disabled".into()))?;
    let mut names = std::collections::BTreeSet::new();
    if (*missing_manifest && (*total != 0 || incomplete.is_none()))
        || passed > total
        || failures.len() > (total - passed) as usize
        || failures
            .first()
            .is_some_and(|f| Some(&f.key.check) != failed.as_ref())
        || failures.iter().any(|f| {
            f.key.check.family() != family
                || f.key.platform.is_some_and(|os| os != *platform)
                || !names.insert(&f.key.check)
        })
        || failed
            .as_ref()
            .is_some_and(|name| name.family() != family || passed >= total)
    {
        return Err(StoreError::Rejected("inconsistent native coverage".into()));
    }
    names.extend(failed);
    for failure in names {
        conn.execute(
            "DELETE FROM nightly_streak WHERE check_name=?1",
            [failure.as_str()],
        )?;
    }
    row.attempt = 0;
    let complete = *total > 0 && passed == total && failed.is_none() && incomplete.is_none();
    row.stalled = stalled(&row, request, complete);
    // A report without a listing never started its checks (no tree was free), and a stopped
    // one ended with its turn. Neither shows that the pin cannot finish.
    row.set_stuck(row.stalled && *total > 0 && !stopped && !missing_manifest);
    row.end_turn(now);
    // A report without a listing (no tree was free, or the manifest was unreadable) measured
    // nothing, and a stopped attempt may have checked fewer exact keys than an earlier one on
    // the same pin. Keep the best count observed for this assignment and its time, never the
    // sum of overlapping passes. Only a complete report below can verify the pin.
    if *total > 0 && (failed.is_some() || *total != row.total || *passed >= row.passed) {
        row.measured = Some(now);
        row.passed = *passed;
        row.total = *total;
    }
    if complete {
        row.failure = None;
    } else if let Some(check) = failed {
        row.failure = Some(check.to_string());
    } else if !row.failure.as_deref().is_some_and(|reason| {
        reason
            .split_once(':')
            .is_some_and(|(owner, _)| owner == family)
    }) {
        // A retry that found no verdict cannot clear the last confirmed failing check, even
        // on a potential repair commit, so the failure keeps its owner until a verdict.
        row.failure = incomplete.as_deref().map(|s| s.chars().take(512).collect());
    }
    if complete {
        row.unfinished = None;
    } else if let Some(check) = failed {
        row.unfinished = Some(format!("`{check}` failed"));
    } else if !stopped && let Some(reason) = incomplete {
        row.unfinished = Some(reason.chars().take(512).collect());
    }
    if complete || !failures.is_empty() {
        native_repairs::record(conn, &mut row, target, failures, complete)?;
    }
    if complete {
        if row.rotation {
            super::rotation::completed(conn, &row, *total, now)?;
        }
        row.verified = Some(target.clone());
        row.passed_at = Some(now);
        row.due = next_due(&row, now);
        row.next_try = row.due;
        row.target = None;
        row.started = None;
    } else {
        row.next_try = now.plus_seconds(row.retry_after());
        // A confirmed failure needs another master before a repair
        // can pass. An interruption resumes at the pinned commit.
        if failed.is_some() || *missing_manifest {
            row.target = None;
            row.started = None;
        }
    }
    save(conn, &row)
}

/// Whether the reported attempt made no progress. A verdict or more passed checks on this
/// assignment is progress, and a repair sweep that reports neither loses its place ahead of the
/// host's other due sweeps. A stopped report without a listing found no spare tree: the sweep
/// was kept from running, so its standing stays. In December 2026 a day-overdue sweep on one
/// host that had passed 32 of 44 checks found no tree once, and four other sweeps went ahead of
/// it while tip verification held master back on it.
fn stalled(row: &Coverage, request: &Request, complete: bool) -> bool {
    let Request::Report {
        passed,
        total,
        failed,
        stopped,
        ..
    } = request
    else {
        return row.stalled;
    };
    if *stopped && *total == 0 {
        return row.stalled;
    }
    !(complete || failed.is_some() || *passed > row.passed)
}

/// Lease the next due sweep of `owned`, never the `yielding` family that is still running.
/// A cloud lease ends with the nightly allocation at `night_end`.
fn claim(
    conn: &Connection,
    owned: impl Iterator<Item = Coverage>,
    master: &ignite_core::ids::Commit,
    yielding: Option<&str>,
    now: Timestamp,
    night_end: Option<Timestamp>,
) -> Result<Reply> {
    let mut reply = Reply::default();
    let owned: Vec<Coverage> = owned.collect();
    if let Some(mut row) = owned
        .iter()
        .filter(|r| r.due <= now && r.next_try <= now)
        .filter(|r| yielding != Some(r.schedule.family.as_str()))
        // A sweep past its repair deadline goes first while its attempts
        // make progress: tip verification holds master back until it
        // passes. One whose attempts never finish takes ordinary turns,
        // so it cannot starve the host's other sweeps. Due sweeps take
        // turns: the one
        // whose last turn began longest ago goes first, and one never
        // claimed before any other. An interrupted matrix keeps its early
        // deadline and its pin, but a later deadline still gets the next
        // turn. Among equals, prefer the earlier deadline, then the one
        // eligible longest.
        .min_by_key(|r| (!r.urgent(now), r.claimed, r.due, r.next_try))
        .cloned()
    {
        reply.reserve = row.reserve(now);
        // The previous lease ran out without a report, so that attempt made no progress.
        if row.attempt != 0 {
            row.stalled = true;
        }
        let stale = stale_pin(&row, master, now);
        if stale {
            row.target = None;
            row.started = None;
        }
        // Counts belong to one assignment. A new inventory starts empty even when the
        // latest master has the same SHA.
        if row.target.is_none() {
            row.measured = None;
            row.passed = 0;
            row.total = 0;
        }
        if row.rotation {
            super::rotation::assign(conn, &mut row)?;
        }
        if row.target.is_none() {
            let shared = if stale {
                None
            } else {
                shared_pin(&row, &owned, now)
            };
            row.target = Some(shared.unwrap_or_else(|| master.clone()));
            row.pinned_share = row.schedule.cpu_minutes;
            row.started = Some(now);
        }
        // Never reuse an assignment from a previous policy, even when
        // rollback and reactivation occur in the same clock tick.
        row.attempt = conn.query_row("SELECT (random() & 9223372036854775807) | 1", [], |r| {
            r.get(0)
        })?;
        // The cloud dispatcher owns its job for the nightly window.
        // An ordinary daemon lease only has to span its retry interval.
        row.next_try =
            night_end.unwrap_or_else(|| now.plus_seconds(ignite_core::tipround::native::TURN_S));
        row.claimed = Some(now);
        if row.rotation {
            row.started.get_or_insert(now);
            let selected = std::mem::take(&mut row.selected);
            save(conn, &row)?;
            row.selected = selected;
        } else {
            save(conn, &row)?;
        }
        reply.job = Some(row);
    }
    Ok(reply)
}

/// How recently another sweep of the host must have been pinned for a new pin to share its
/// commit (see [`shared_pin`]).
const SHARED_PIN_S: f64 = 4.0 * ignite_core::tipround::native::TURN_S;

/// The commit a sweep that needs a new pin shares with the host's other sweeps, instead of the
/// current `master`: the newest pin among the host's other host sweeps that was set within
/// [`SHARED_PIN_S`]. `None` pins `master`.
///
/// A sweep runs in a landing tree reset to its pin and builds the family's products there, and
/// the host's due sweeps take turns of half an hour. When each sweep pinned whatever `master`
/// was at its own claim, two sweeps of one host alternated between two commits, and every turn
/// rebuilt the products for its pin. From 2026-12-16 to 2026-12-19 one macOS host built
/// `client-headless` 84 times at 9 commits for its sweeps, about 10 core-hours, and the landings
/// that took those trees next built back to `staging`. A pin set within two hours was `master`
/// then, so a sweep verifies a commit no older than a resumed sweep already does.
///
/// A sweep whose last attempt found a failure, or whose pin went stale, needs `master` itself:
/// a repair can pass only on a later commit, and a stale pin moves to take master's changes. A
/// rotation pins a promoted prefix of its own, and a pin this sweep has already verified would
/// verify nothing new.
fn shared_pin(
    row: &Coverage,
    owned: &[Coverage],
    now: Timestamp,
) -> Option<ignite_core::ids::Commit> {
    if row.rotation || row.failure.is_some() || row.stuck {
        return None;
    }
    owned
        .iter()
        .filter(|other| {
            !other.schedule.same_sweep(&row.schedule) && !other.rotation && !other.schedule.cloud
        })
        .filter_map(|other| Some((other.started?, other.target.as_ref()?)))
        .filter(|(started, pin)| {
            now.seconds_since(*started) < SHARED_PIN_S && row.verified.as_ref() != Some(*pin)
        })
        .max_by_key(|(started, _)| *started)
        .map(|(_, pin)| pin.clone())
}

/// Whether the claim moves an interrupted host sweep from its pin to `master`. A pin keeps the
/// listing and inputs of its commit, and an interruption otherwise keeps the pin until a full
/// pass, so a change on master that would let the sweep finish could never reach it. The pin
/// moves, when `master` has moved on, in three cases:
/// - Its latest attempt ran its listing and made no progress (`stuck`): it was killed as hung,
///   or its command failed before a verdict. A retry on the same commit would only repeat that.
///   An attempt that found no free tree, ended with its turn or lost its lease keeps the pin. In
///   December 2026 jarvis retried a `client-interface-frame-limits` pin for days after master
///   had cut the check from 35 CPU-minutes of silent output to a three-minute sample, because
///   the old pin was killed at the 900-second hang limit every time.
/// - The family's CPU share on master differs from its share when the sweep was pinned
///   (`pinned_share`), so master declares the family differently. On cygnus in December 2026 a
///   `client-interface-nightly` pin kept its listing of 283,712 checks after master cut the
///   listing to a daily slice. A row pinned before the share was recorded counts as changed.
/// - It has held the pin for a whole schedule interval, and at least the day after which an
///   overdue sweep needs repair. A shorter wait, such as a reserved retry after a landing took
///   its tree while the sweep progressed, keeps the pin.
///
/// The new pin loses no progress that still counts: a check that passed with the same inputs is
/// reused from the cache. A nightly rotation pins a promoted prefix rather than `master`, so only
/// the day bound applies to it.
fn stale_pin(row: &Coverage, master: &ignite_core::ids::Commit, now: Timestamp) -> bool {
    !row.schedule.cloud
        && row.target.as_ref().is_some_and(|pin| pin != master)
        && ((!row.rotation && (row.stuck || row.pinned_share != row.schedule.cpu_minutes))
            || row.started.is_some_and(|at| {
                let interval = f64::from(row.schedule.hours) * 3600.;
                now.seconds_since(at) >= interval.max(ignite_core::tipround::native::REPAIR_AFTER_S)
            }))
}

#[cfg(test)]
#[path = "native_coverage_repin_tests.rs"]
mod repin_tests;

#[cfg(test)]
#[path = "native_coverage_share_tests.rs"]
mod share_tests;

#[cfg(test)]
#[path = "native_coverage_stall_tests.rs"]
mod stall_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::{fleet, open_in_memory};
    use ignite_core::{config::Os, ids::Commit, protocol::hub::MachineRegister};

    pub(super) fn now(seconds: f64) -> Timestamp {
        Timestamp::EPOCH.plus_seconds(seconds)
    }
    pub(super) fn schedule() -> Schedule {
        Schedule {
            cloud: false,
            reserved: false,
            family: "ios".into(),
            host: Some("primary".into()),
            platform: Os::Macos,
            hours: 6,
            cpu_minutes: None,
        }
    }
    pub(super) fn claim(master: &str) -> Request {
        Request::Claim {
            master: Commit::new(master).unwrap(),
            yielding: None,
        }
    }
    pub(super) fn report(job: &Coverage, passed: u32) -> Request {
        Request::Report {
            family: job.schedule.family.clone(),
            platform: job.schedule.platform,
            target: job.target.clone().unwrap(),
            attempt: job.attempt,
            passed,
            total: 2,
            failed: None,
            incomplete: None,
            failures: Vec::new(),
            missing_manifest: false,
            stopped: false,
        }
    }
    pub(super) fn setup() -> (Connection, MachineId, MachineId) {
        setup_with(open_in_memory().unwrap())
    }
    fn setup_with(conn: Connection) -> (Connection, MachineId, MachineId) {
        publish(&conn, &[schedule()], now(0.0)).unwrap();
        let host = MachineId::new("m-1").unwrap();
        let peer = MachineId::new("m-2").unwrap();
        for (id, name) in [(&host, "primary"), (&peer, "other")] {
            fleet::register(
                &conn,
                &MachineRegister {
                    machine: id.clone(),
                    name: name.into(),
                    os: Os::Macos,
                    cores: 4,
                    memory_mb: 4096,
                    families: Vec::new(),
                    version: String::new(),
                },
                now(0.0),
            )
            .unwrap();
        }
        (conn, host, peer)
    }

    fn publish_families(conn: &Connection, count: usize) {
        let schedules: Vec<_> = (0..count)
            .map(|i| Schedule {
                family: format!("family-{i}"),
                ..schedule()
            })
            .collect();
        publish(conn, &schedules, now(0.0)).unwrap();
    }

    #[test]
    fn equally_due_sweeps_take_turns_without_a_spare_tree_then_verify_their_pins_once() {
        use ignite_core::tipround::native::RESERVE_AFTER_S;
        use std::collections::{BTreeMap, BTreeSet};

        let (mut conn, host, _) = setup();
        publish_families(&conn, 10);
        let mut first = BTreeMap::new();
        // The daemon claims one sweep per minute. All ten qualify for
        // the reserve on their second turn, before any tree is free.
        for round in 0..4 {
            let mut seen = BTreeSet::new();
            for slot in 0..10 {
                let minute = round * 10 + slot;
                let at = now(RESERVE_AFTER_S + f64::from(minute - 10) * 60.0);
                let master = format!("{minute:04x}");
                let reply = apply(&mut conn, &host, &claim(&master), at).unwrap();
                assert_eq!(reply.reserve, round > 0);
                let job = reply.job.unwrap();
                let family = &job.schedule.family;
                assert!(
                    seen.insert(family.clone()),
                    "{family} repeated in round {round}"
                );
                assert_eq!(job.due, now(0.0));
                assert_eq!(job.verified, None);
                if round == 0 {
                    // Each later sweep shares the first one's pin (see `shared_pin`).
                    assert_eq!(job.target.as_ref().unwrap().as_str(), "0000");
                    first.insert(family.clone(), job.clone());
                } else {
                    let original = &first[family];
                    assert_eq!(job.target, original.target);
                    assert_eq!(job.started, original.started);
                    assert!(apply(&mut conn, &host, &report(original, 2), at).is_err());
                }
                if round < 3 {
                    let mut unavailable = report(&job, 0);
                    if let Request::Report {
                        total, incomplete, ..
                    } = &mut unavailable
                    {
                        *total = 0;
                        *incomplete = Some("no spare tree for platform checks".into());
                    }
                    apply(&mut conn, &host, &unavailable, at).unwrap();
                } else {
                    apply(&mut conn, &host, &report(&job, 2), at).unwrap();
                }
            }
        }
        for row in active(&conn).unwrap() {
            assert_eq!(
                row.verified,
                first.remove(&row.schedule.family).unwrap().target
            );
        }
        assert!(first.is_empty());
    }

    #[test]
    fn equally_due_sweeps_take_turns_when_leases_expire_without_reports() {
        let (mut conn, host, _) = setup();
        publish_families(&conn, 2);
        let mut take = |seconds| {
            apply(&mut conn, &host, &claim("aaaa"), now(seconds))
                .unwrap()
                .job
        };
        let first = take(0.0).unwrap();
        let second = take(60.0).unwrap();
        assert_ne!(first.schedule, second.schedule);
        assert!(take(1799.0).is_none());
        assert_eq!(take(1800.0).unwrap().schedule, first.schedule);
        // Both leases have expired. The second family has waited longer.
        let retry = take(3600.0).unwrap();
        assert_eq!(retry.schedule, second.schedule);
        assert!(apply(&mut conn, &host, &report(&second, 2), now(3601.0)).is_err());
        apply(&mut conn, &host, &report(&retry, 2), now(3602.0)).unwrap();
    }

    /// After a host was off for a day, a family past its repair deadline, which holds master
    /// back, waited behind due families that had had their turn longer ago. It now goes first.
    #[test]
    fn a_sweep_past_its_repair_deadline_is_claimed_before_older_turns() {
        use ignite_core::tipround::native::REPAIR_AFTER_S;

        let (mut conn, host, _) = setup();
        publish_families(&conn, 2);
        let take = |conn: &mut Connection, seconds| {
            apply(conn, &host, &claim("aaaa"), now(seconds))
                .unwrap()
                .job
                .unwrap()
        };
        let passed = take(&mut conn, 0.0);
        let lapsed = take(&mut conn, 60.0);
        apply(&mut conn, &host, &report(&passed, 2), now(100.0)).unwrap();
        // The passed family is due again six hours later, so at the lapsed family's repair
        // deadline both are due, and the passed family's last turn began first.
        let next = take(&mut conn, REPAIR_AFTER_S);
        assert_eq!(next.schedule, lapsed.schedule);
        assert_eq!(next.target, lapsed.target);
    }

    /// A large matrix due first and interrupted on its pin used to win every claim against
    /// daily sweeps due later. Due sweeps now take turns, oldest turn first, and the matrix
    /// keeps its pin and its deadline while it waits.
    #[test]
    fn an_interrupted_early_matrix_takes_turns_with_later_daily_deadlines() {
        let (mut conn, host, _) = setup();
        let daily = |family: &str| Schedule {
            family: family.into(),
            hours: 24,
            ..schedule()
        };
        let yielding = |family: &str| Request::Claim {
            master: Commit::new("bbbb").unwrap(),
            yielding: Some(family.into()),
        };
        let matrix = apply(&mut conn, &host, &claim("aaaa"), now(0.))
            .unwrap()
            .job
            .unwrap();
        // Alone, a running sweep keeps its turn: its own family is never offered.
        assert!(
            apply(&mut conn, &host, &yielding("ios"), now(1800.))
                .unwrap()
                .job
                .is_none()
        );
        // Published one at a time, so both are due now rather than spread over the day.
        let all = [schedule(), daily("nightly-a"), daily("nightly-b")];
        publish(&conn, &all[..2], now(3000.)).unwrap();
        publish(&conn, &all, now(3000.)).unwrap();
        let interrupt = |conn: &mut Connection, job: &Coverage, seconds: f64| {
            let mut stopped = report(job, 1);
            if let Request::Report { incomplete, .. } = &mut stopped {
                *incomplete = Some("native sweep stopped".into());
            }
            apply(conn, &host, &stopped, now(seconds)).unwrap();
        };
        let take = |conn: &mut Connection, request: &Request, seconds: f64| {
            apply(conn, &host, request, now(seconds))
                .unwrap()
                .job
                .unwrap()
        };
        let mut order = Vec::new();
        let mut running = matrix.clone();
        for turn in 0..3 {
            let at = 3600. + f64::from(turn) * 1800.;
            let next = take(&mut conn, &yielding(&running.schedule.family), at);
            interrupt(&mut conn, &running, at + 1.);
            order.push(next.schedule.family.clone());
            running = next;
        }
        assert_eq!(order, ["nightly-a", "nightly-b", "ios"]);
        assert_eq!(running.target, matrix.target);
        assert_eq!((running.due, running.started), (now(0.), matrix.started));
        assert!(apply(&mut conn, &host, &report(&matrix, 2), now(9000.)).is_err());
        apply(&mut conn, &host, &report(&running, 2), now(9001.)).unwrap();
        for (family, at) in [("nightly-a", 9400.), ("nightly-b", 9402.)] {
            let job = take(&mut conn, &claim("cccc"), at);
            assert_eq!(job.schedule.family, family);
            apply(&mut conn, &host, &report(&job, 2), now(at + 1.)).unwrap();
        }
        // The daily sweeps were first pinned within two hours of the matrix's pin, so they
        // share it rather than pin `bbbb` (see `shared_pin`).
        for row in active(&conn).unwrap() {
            assert_eq!(row.verified.unwrap().as_str(), "aaaa");
            assert!(row.failure.is_none() && row.due > now(9000.));
        }
    }

    #[test]
    fn a_retry_keeps_its_master_and_rejects_old_or_foreign_reports() {
        let (mut conn, host, peer) = setup();
        assert!(
            apply(&mut conn, &peer, &claim("aaaa"), now(1.0))
                .unwrap()
                .job
                .is_none()
        );
        let first = apply(&mut conn, &host, &claim("aaaa"), now(2.0))
            .unwrap()
            .job
            .unwrap();
        assert!(apply(&mut conn, &peer, &report(&first, 2), now(3.0)).is_err());
        apply(&mut conn, &host, &report(&first, 1), now(4.0)).unwrap();
        assert!(apply(&mut conn, &host, &report(&first, 2), now(5.0)).is_err());
        publish(&conn, &[schedule()], now(6.0)).unwrap();
        let row = active(&conn).unwrap().pop().unwrap();
        assert_eq!(row.verified, None);
        assert_eq!((row.passed, row.total), (1, 2));
        let retry = apply(&mut conn, &host, &claim("bbbb"), now(304.0))
            .unwrap()
            .job
            .unwrap();
        assert_eq!(first.target, retry.target);
        let next = apply(&mut conn, &host, &claim("cccc"), now(21600.0)).unwrap();
        assert!(next.reserve);
        let next = next.job.unwrap();
        assert_eq!(retry.target, next.target);
        assert!(apply(&mut conn, &host, &report(&retry, 2), now(21601.0)).is_err());
        apply(&mut conn, &host, &report(&next, 2), now(21602.0)).unwrap();
        assert!(
            apply(&mut conn, &host, &claim("dddd"), now(43201.0))
                .unwrap()
                .job
                .is_none()
        );
        let later = apply(&mut conn, &host, &claim("dddd"), now(43202.0))
            .unwrap()
            .job
            .unwrap();
        assert_eq!(later.verified, first.target);
        assert_eq!(later.target.unwrap().as_str(), "dddd");
    }
    #[test]
    fn a_restart_and_shorter_retries_keep_progress_but_cannot_complete_the_pin() {
        let path =
            ignite_core::test_files::temp_dir().join(format!("native-{}.db", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let (mut conn, host, _) = setup_with(crate::hub::open(&path).unwrap());
        let take = |conn: &mut Connection, at| {
            apply(conn, &host, &claim("aaaa"), now(at))
                .unwrap()
                .job
                .unwrap()
        };
        let first = take(&mut conn, 0.);
        let mut interrupted = report(&first, 1);
        if let Request::Report { incomplete, .. } = &mut interrupted {
            *incomplete = Some("native sweep stopped".into());
        }
        apply(&mut conn, &host, &interrupted, now(1.)).unwrap();
        drop(conn);
        let mut conn = crate::hub::open(&path).unwrap();
        publish(&conn, &[schedule()], now(300.)).unwrap();
        for (at, total) in [(301., 0), (602., 2)] {
            let retry = take(&mut conn, at);
            assert_eq!((retry.passed, retry.total), (1, 2));
            assert_eq!(retry.measured, Some(now(1.)));
            assert_eq!(retry.verified, None);
            let mut empty = report(&retry, 0);
            if let Request::Report {
                total: n,
                incomplete,
                ..
            } = &mut empty
            {
                *n = total;
                *incomplete = Some("native sweep stopped".into());
            }
            apply(&mut conn, &host, &empty, now(at + 1.)).unwrap();
        }
        let last = take(&mut conn, 903.);
        assert_eq!((last.passed, last.total), (1, 2));
        assert_eq!(last.measured, Some(now(1.)));
        assert_eq!(last.due, first.due);
        assert_eq!(last.verified, None);
        let mut wrong = report(&last, 2);
        if let Request::Report { target, .. } = &mut wrong {
            *target = Commit::new("bbbb").unwrap();
        }
        assert!(apply(&mut conn, &host, &wrong, now(904.)).is_err());
        assert!(apply(&mut conn, &host, &report(&first, 2), now(904.)).is_err());
        apply(&mut conn, &host, &report(&last, 2), now(905.)).unwrap();
        let next = take(&mut conn, 905. + 21600.);
        assert_eq!(next.verified, first.target);
        assert_eq!((next.passed, next.total, next.measured), (0, 0, None));
        drop(conn);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn an_older_dashboard_snapshot_and_a_rolled_back_policy_have_no_sweeps() {
        assert!(
            active(&Connection::open_in_memory().unwrap())
                .unwrap()
                .is_empty()
        );
        let (mut conn, host, _) = setup();
        let first = apply(&mut conn, &host, &claim("aaaa"), now(1.0))
            .unwrap()
            .job
            .unwrap();
        publish(&conn, &[], now(1.0)).unwrap();
        assert!(active(&conn).unwrap().is_empty());
        assert!(apply(&mut conn, &host, &report(&first, 2), now(1.0)).is_err());
        publish(&conn, &[schedule()], now(1.0)).unwrap();
        let retry = apply(&mut conn, &host, &claim("aaaa"), now(1.0))
            .unwrap()
            .job
            .unwrap();
        assert!(apply(&mut conn, &host, &report(&first, 2), now(2.0)).is_err());
        assert!(apply(&mut conn, &host, &report(&retry, 3), now(3.0)).is_err());
        assert!(active(&conn).unwrap()[0].repair(now(86401.0)));
    }

    #[test]
    fn a_missing_declaration_waits_for_the_next_master_and_never_certifies_the_old_one() {
        let (mut conn, host, _) = setup();
        let job = apply(&mut conn, &host, &claim("aaaa"), now(1.0))
            .unwrap()
            .job
            .unwrap();
        let mut pending = report(&job, 0);
        if let Request::Report {
            missing_manifest,
            total,
            incomplete,
            ..
        } = &mut pending
        {
            *missing_manifest = true;
            *total = 0;
            *incomplete = Some("this master does not include the family".into());
        }
        apply(&mut conn, &host, &pending, now(3.0)).unwrap();
        let next = apply(&mut conn, &host, &claim("bbbb"), now(303.0))
            .unwrap()
            .job
            .unwrap();
        assert_eq!(next.target.unwrap().as_str(), "bbbb");
        assert!(next.verified.is_none());
    }

    #[test]
    fn only_a_complete_daily_inventory_resets_the_deadline() {
        let (mut conn, host, _) = setup();
        let daily = Schedule {
            hours: 24,
            ..schedule()
        };
        publish(&conn, &[daily], now(0.)).unwrap();
        let start = |conn: &mut Connection, master, seconds| {
            let reply = apply(conn, &host, &claim(master), now(seconds)).unwrap();
            assert!(reply.reserve);
            reply.job.unwrap()
        };
        let first = start(&mut conn, "aaaa", 21600.);
        let mut empty = report(&first, 0);
        if let Request::Report { total, .. } = &mut empty {
            *total = 0;
        }
        apply(&mut conn, &host, &empty, now(21601.)).unwrap();

        let partial = start(&mut conn, "bbbb", 21901.);
        assert_eq!(partial.target, first.target);
        apply(&mut conn, &host, &report(&partial, 1), now(21902.)).unwrap();
        let stopped = start(&mut conn, "bbbb", 22202.);
        assert_eq!(stopped.target, first.target);
        let mut interrupted = report(&stopped, 2);
        if let Request::Report { incomplete, .. } = &mut interrupted {
            *incomplete = Some("stopped before the sweep finished".into());
        }
        apply(&mut conn, &host, &interrupted, now(22203.)).unwrap();
        let retry = start(&mut conn, "bbbb", 22503.);
        assert_eq!(retry.target, first.target);
        let mut failure = report(&retry, 1);
        if let Request::Report { failed, .. } = &mut failure {
            *failed = Some(ignite_core::ids::CheckName::new("ios:b").unwrap());
        }
        apply(&mut conn, &host, &failure, now(22504.)).unwrap();
        let repaired = start(&mut conn, "cccc", 22804.);
        assert_eq!(repaired.target.as_ref().unwrap().as_str(), "cccc");
        assert_eq!(repaired.failure.as_deref(), Some("ios:b"));
        assert_eq!(repaired.due, now(0.));
        assert!(repaired.verified.is_none());
        assert_eq!((repaired.passed, repaired.total), (0, 0));
        let mut interrupted = report(&repaired, 1);
        if let Request::Report { incomplete, .. } = &mut interrupted {
            *incomplete = Some("native sweep stopped".into());
        }
        apply(&mut conn, &host, &interrupted, now(22805.)).unwrap();
        let repaired = start(&mut conn, "dddd", 23105.);
        assert_eq!(repaired.failure.as_deref(), Some("ios:b"));
        assert_eq!(repaired.target.as_ref().unwrap().as_str(), "cccc");
        apply(&mut conn, &host, &report(&repaired, 2), now(23106.)).unwrap();
        let row = active(&conn).unwrap().pop().unwrap();
        assert_eq!(row.verified, repaired.target);
        assert_eq!(row.due, now(86400.));
        assert!(row.failure.is_none());
    }

    #[test]
    fn a_late_daily_sweep_skips_missed_intervals_and_keeps_its_boundary() {
        let (mut conn, host, _) = setup();
        let daily = Schedule {
            hours: 24,
            ..schedule()
        };
        let start = now(123.456);
        publish(&conn, &[daily], start).unwrap();
        let day = 86_400.;
        let take = |conn: &mut Connection, at| apply(conn, &host, &claim("aaaa"), at).unwrap().job;
        let first = take(&mut conn, start).unwrap();
        let late = start.plus_seconds(2. * day + 600.);
        apply(&mut conn, &host, &report(&first, 2), late).unwrap();
        let next = start.plus_seconds(3. * day);
        assert!(take(&mut conn, next.plus_seconds(-0.001)).is_none());
        let second = take(&mut conn, next).unwrap();
        assert_eq!(second.due, next);
        // A pass exactly on a later boundary covers that interval too.
        let boundary = next.plus_seconds(day);
        apply(&mut conn, &host, &report(&second, 2), boundary).unwrap();
        assert!(take(&mut conn, boundary).is_none());
        assert_eq!(active(&conn).unwrap()[0].due, boundary.plus_seconds(day));
    }

    #[test]
    fn nightly_cloud_work_is_separate_from_local_attempts_and_requires_the_live_pin() {
        let (mut conn, host, _) = setup();
        let mut nightly = schedule();
        nightly.cloud = true;
        nightly.hours = 24;
        publish(&conn, &[nightly], now(0.0)).unwrap();
        assert!(
            apply(&mut conn, &host, &claim("aaaa"), now(1.0))
                .unwrap()
                .job
                .is_none()
        );
        let target = Commit::new("bbbb").unwrap();
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .unwrap();
        let expires = now(NIGHT_S);
        let leased = claim_cloud(&tx, "ios", &target, expires, now(1.0))
            .unwrap()
            .unwrap();
        assert_eq!(leased.target.as_ref(), Some(&target));
        assert!(
            claim_cloud(&tx, "ios", &target, expires, now(2.0))
                .unwrap()
                .is_none()
        );
        let advanced = Commit::new("cccc").unwrap();
        assert!(
            claim_cloud(&tx, "ios", &advanced, expires, now(7201.0))
                .unwrap()
                .is_none()
        );
        tx.commit().unwrap();
        let result = report(&leased, 2);
        assert!(apply(&mut conn, &host, &result, now(7202.0)).is_err());
        report_cloud(&conn, &result, now(7202.0)).unwrap();
        assert!(report_cloud(&conn, &result, now(7203.0)).is_err());
        let mut row = active(&conn).unwrap().pop().unwrap();
        assert_eq!(row.verified, Some(target));
        assert_eq!(row.due, now(86_400.));
        assert!(
            claim_cloud(&conn, "ios", &advanced, expires, now(7204.))
                .unwrap()
                .is_none()
        );

        // Simulate the deadline a previous hub stored after this pass.
        row.due = now(86_400. + 7202.);
        row.next_try = row.due;
        save(&conn, &row).unwrap();
        let next = now(86_400.);
        let job = claim_cloud(&conn, "ios", &advanced, next.plus_seconds(NIGHT_S), next)
            .unwrap()
            .unwrap();
        assert_eq!(job.target, Some(advanced));
        assert_eq!(job.due, next);
    }

    #[test]
    fn new_daily_sweeps_spread_over_the_day_and_a_reserved_one_claims_the_reserve_when_due() {
        let (mut conn, host, _) = setup();
        let daily = |family: &str, reserved, host: &str| Schedule {
            family: family.into(),
            hours: 24,
            reserved,
            host: Some(host.into()),
            ..schedule()
        };
        let schedules = [
            schedule(),
            daily("a", true, "primary"),
            daily("b", false, "primary"),
            daily("c", true, "primary"),
            daily("d", true, "other"),
        ];
        let start = now(100.0);
        publish(&conn, &schedules, start).unwrap();
        let due = |conn: &Connection, family: &str| {
            let row = active(conn)
                .unwrap()
                .into_iter()
                .find(|r| r.schedule.family == family)
                .unwrap();
            (row.due, row.next_try)
        };
        // The six-hour sweep was published earlier and keeps its deadline.
        assert_eq!(due(&conn, "ios").0, now(0.0));
        for (family, hours) in [("a", 0.0), ("b", 8.0), ("c", 16.0), ("d", 0.0)] {
            let at = start.plus_seconds(hours * 3600.0);
            assert_eq!(due(&conn, family), (at, at), "{family}");
        }
        // Another publication with one more sweep moves none of the others.
        let mut more = schedules.to_vec();
        more.push(daily("e", false, "primary"));
        publish(&conn, &more, now(200.0)).unwrap();
        assert_eq!(due(&conn, "c").0, start.plus_seconds(16.0 * 3600.0));
        assert_eq!(due(&conn, "e").0, now(200.0));

        // Before it is due the reserved sweep is not offered; once due it takes the reserve
        // at once, while an ordinary daily sweep waits six hours overdue for it.
        let rows = active(&conn).unwrap();
        let row = |family: &str| rows.iter().find(|r| r.schedule.family == family).unwrap();
        let c_due = row("c").due;
        assert!(!row("c").reserve(c_due.plus_seconds(-1.0)));
        assert!(row("c").reserve(c_due));
        assert!(!row("b").reserve(row("b").due.plus_seconds(3600.0)));
        let ios = apply(&mut conn, &host, &claim("aaaa"), start).unwrap();
        assert_eq!(ios.job.unwrap().schedule.family, "ios");
        assert!(!ios.reserve);
        let a = apply(&mut conn, &host, &claim("aaaa"), start).unwrap();
        assert_eq!(a.job.unwrap().schedule.family, "a");
        assert!(a.reserve);
    }
}
