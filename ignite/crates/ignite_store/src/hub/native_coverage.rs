//! The current policy assigns each native sweep to one host. Only the owner
//! of the latest attempt on the pinned master can report coverage for it.

use crate::hub::audits::nightly::NIGHT_S;
use crate::{Result, StoreError};
use ignite_core::ids::{CheckName, MachineId};
use ignite_core::time::Timestamp;
use ignite_core::tipround::native::{Blocker, Coverage, Reply, Request, Schedule};
use rusqlite::{Connection, TransactionBehavior, params};
use std::collections::BTreeSet;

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
        Request::ClaimOverdue { master, yielding } => {
            let overdue = owned.filter(|row| row.reserve(now));
            return claim(conn, overdue, master, Some(yielding), now, night_end);
        }
        Request::Report { .. } => accept(conn, owned, request, now)?,
    }
    Ok(Reply::default())
}

/// Validate the entire report before clearing the nightly streak of any failed check.
fn validated_failures(request: &Request) -> Result<BTreeSet<&CheckName>> {
    let Request::Report {
        family,
        platform,
        passed,
        found,
        total,
        failed,
        failures,
        incomplete,
        missing_manifest,
        blocked,
        stopped,
        ..
    } = request
    else {
        unreachable!("only reports reach acceptance");
    };
    let mut names = BTreeSet::new();
    if (*missing_manifest && (*total != 0 || incomplete.is_none()))
        || (blocked.is_some() && (incomplete.is_none() || *missing_manifest))
        || (*blocked == Some(Blocker::NoTree) && (!stopped || *total != 0))
        || (*blocked == Some(Blocker::Build) && *stopped)
        || passed.checked_add(*found).is_none_or(|n| n > *total)
        || failures.len() > (total - passed - found) as usize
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
            .is_some_and(|name| name.family() != family || passed + found >= *total)
    {
        return Err(StoreError::Rejected("inconsistent native coverage".into()));
    }
    names.extend(failed);
    Ok(names)
}

fn accept(
    conn: &Connection,
    owned: impl Iterator<Item = Coverage>,
    request: &Request,
    now: Timestamp,
) -> Result<()> {
    let Request::Report {
        family,
        platform,
        target,
        attempt,
        passed,
        found,
        total,
        failed,
        failures,
        incomplete,
        missing_manifest,
        blocked,
        stopped,
        repaired,
    } = request
    else {
        unreachable!("only reports reach acceptance");
    };
    let owned: Vec<Coverage> = owned.collect();
    let mut row = owned
        .iter()
        .find(|r| {
            r.schedule.family == *family
                && r.schedule.platform == *platform
                && r.attempt != 0
                && r.attempt == *attempt
                && r.target.as_ref() == Some(target)
        })
        .cloned()
        .ok_or_else(|| StoreError::Rejected("the native sweep was replaced or disabled".into()))?;
    for failure in validated_failures(request)? {
        conn.execute(
            "DELETE FROM nightly_streak WHERE check_name=?1",
            [failure.as_str()],
        )?;
    }
    row.attempt = 0;
    // An exploration check that found a fault has given its verdict, and the finding is filed on
    // a ticket of its own. A pass was once required of every check, so one interface fault kept
    // `client-corpus` overdue for days on cygnus in December 2026: each turn that ended after a
    // failed check also dropped the pin, and the next turn began all 44 checks again.
    let answered = passed.saturating_add(*found);
    let complete =
        !stopped && *total > 0 && answered == *total && failed.is_none() && incomplete.is_none();
    row.stalled = stalled(&row, request, complete);
    // A failed prerequisite can block the listing itself. Finding no tree says nothing
    // about whether the previous build would still fail on this pin.
    if *blocked != Some(Blocker::NoTree) {
        let ran = *total > 0 || *blocked == Some(Blocker::Build);
        row.set_stuck(row.stalled && ran && !stopped && !missing_manifest);
    }
    if *blocked == Some(Blocker::NoTree) {
        // It never ran, so it keeps the place its last real turn gave it. A refusal once counted
        // as a turn: on cygnus in December 2026 every due sweep was refused a tree within ten
        // minutes, and `oracle-nightly`, two days overdue, then waited behind all of them. Later
        // that month seven of nine turns of `client-interface-nightly` were refusals before it
        // was a day overdue, so it became so with 85% of its checks passed.
        row.claimed = row.turns.last().map(|turn| turn.start);
    } else {
        row.end_turn(now);
    }
    // A report without a listing (no tree was free, or the manifest was unreadable) measured
    // nothing, and a stopped attempt may have checked fewer exact keys than an earlier one on
    // the same pin. Keep the best count observed for this assignment and its time, never the
    // sum of overlapping passes. Only a complete report below can verify the pin.
    if *total > 0 && (failed.is_some() || *total != row.total || answered >= row.answered()) {
        row.measured = Some(now);
        row.passed = *passed;
        row.found = *found;
        row.total = *total;
    }
    if complete {
        row.failure = None;
    } else if let Some(check) = failed {
        row.failure = Some(check.to_string());
    } else if *found > 0 || *repaired || !row.failing() {
        // Only an exploration reports `found`, and a failed check of one needs no owner here.
        // A retry that found no verdict cannot clear the last confirmed failing check, even
        // on a potential repair commit, so the failure keeps its owner until a verdict. A pass
        // of that check is one. The sweep once stayed `failing` until a full pass, so it kept
        // waiting for ordinary turns after its repair, too few to finish a long matrix.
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
        row.next_try = now.plus_seconds(retry_wait(&owned, &row, *blocked, now));
        // A confirmed failure needs another master before a repair
        // can pass. An interruption resumes at the pinned commit.
        if failed.is_some() || *missing_manifest {
            row.target = None;
            row.started = None;
        }
    }
    save(conn, &row)
}

/// Seconds until the unfinished sweep `row` is offered again. A sweep past its repair deadline
/// may take any tree that another may, so no other sweep waits while it asks again. One that is
/// less late may be refused a tree that another due sweep of `owned` could take, so the others
/// ask before it does.
fn retry_wait(owned: &[Coverage], row: &Coverage, blocked: Option<Blocker>, now: Timestamp) -> f64 {
    let contested = blocked == Some(Blocker::NoTree)
        && !row.repair(now)
        && owned
            .iter()
            .any(|other| other.due <= now && !other.schedule.same_sweep(&row.schedule));
    if contested {
        ignite_core::tipround::native::RETRY_S
    } else {
        row.retry_after(blocked)
    }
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
        found,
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
    !(complete || failed.is_some() || passed.saturating_add(*found) > row.answered())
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
        // passes. One whose attempts never finish, or that has a failing
        // check, takes ordinary turns, so it cannot starve the host's
        // other sweeps. Due sweeps take turns: the one whose last turn began longest ago goes first, and one never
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
            row.stuck = false;
            row.target = None;
            row.started = None;
        }
        // Counts belong to one assignment. A new inventory starts empty even when the
        // latest master has the same SHA.
        if row.target.is_none() {
            row.measured = None;
            row.passed = 0;
            row.found = 0;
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
        // An ordinary daemon lease spans the sweep's turn, which is longer for a stalled one.
        row.next_try = night_end.unwrap_or_else(|| now.plus_seconds(row.turn_s()));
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
/// moves, when `master` has moved on, in four cases:
/// - A build, the listing or a listed suite ended without progress (`stuck`). A tree denial, stop or
///   lost lease alone cannot show that the pin is stuck. In December 2026 jarvis retried
///   a `client-interface-frame-limits` pin for days after master had cut the check from
///   35 CPU-minutes of silent output to a three-minute sample. The check on the old pin
///   reached the 900-second hang limit every time. Later that month cygnus's `oracle-nightly`
///   listing hung on a pin for a day after master had split the listing into pages.
/// - The family's CPU share on master differs from its share when the sweep was pinned
///   (`pinned_share`), so master declares the family differently. On cygnus in December 2026 a
///   `client-interface-nightly` pin kept its listing of 283,712 checks after master cut the
///   listing to a daily slice. A row pinned before the share was recorded counts as changed.
/// - It is past its repair deadline and its latest attempt used the longest turn a sweep gets
///   without passing one more check ([`wasted_turn`]).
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
        && ((!row.rotation
            && (row.stuck
                || row.pinned_share != row.schedule.cpu_minutes
                || wasted_turn(row, now)))
            || row.started.is_some_and(|at| {
                let interval = f64::from(row.schedule.hours) * 3600.;
                now.seconds_since(at) >= interval.max(ignite_core::tipround::native::REPAIR_AFTER_S)
            }))
}

/// Whether a sweep past its repair deadline reported that its latest attempt made no progress in
/// a turn of [`STALLED_TURN_S`], the longest there is. Another such turn on the same pin may
/// end the same way, and the pin keeps out any fix that has reached master since. A shorter
/// attempt, such as one that found no tree or lost it to a landing, says nothing about the pin.
/// On cygnus in December 2026 two turns of a `client-windows-test` sweep ran out in the suite
/// `vellum_client`, on a pin older than the fix for two tests of that suite that master had.
///
/// [`STALLED_TURN_S`]: ignite_core::tipround::native::STALLED_TURN_S
fn wasted_turn(row: &Coverage, now: Timestamp) -> bool {
    row.repair(now)
        && row.stalled
        // An attempt without a report has no turn on record, so the last one is older.
        && row.attempt == 0
        && row.turns.last().is_some_and(|turn| {
            turn.end.seconds_since(turn.start) >= ignite_core::tipround::native::STALLED_TURN_S
        })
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
#[path = "native_coverage_tests.rs"]
mod tests;
