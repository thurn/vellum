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

/// The nightly dispatcher checks the work token and the clean checkout
/// before it commits the report with the rest of the job's evidence.
pub fn report_cloud(conn: &Connection, request: &Request, now: Timestamp) -> Result<()> {
    report_leased(conn, |r| r.schedule.cloud, request, now)
}

/// Records a cloud session's report on the sweep it was leased, `schedule`, which is a cloud
/// schedule. The report must still name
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
        cursor,
        cpu_ms,
        cleared,
        finished,
        ..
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
    // A failed check has its result as much as a passed one, and its failure gets a ticket of its
    // own. A pass was once required of every check, so four failures among 56,288 checks of
    // `client-interface-nightly` kept it overdue for days on cygnus in December 2026.
    let failing = (failures.len() as u32).max(u32::from(failed.is_some()));
    let answered = passed.saturating_add(*found);
    let complete = !stopped
        && *total > 0
        && answered.saturating_add(failing) == *total
        // A rotation is evidence of an exact list of passes, so a failure leaves it unfinished.
        && (!row.rotation || (failed.is_none() && incomplete.is_none()));
    let gave = complete || failed.is_some() || answered > row.answered();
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
        // minutes, and `oracle-nightly` then waited behind all of them.
        row.claimed = row.turns.last().map(|turn| turn.start);
    } else {
        let began = row.claimed.unwrap_or(now);
        row.end_turn(now);
        row.count_attempt(gave, began, now);
        // An attempt without a result used its turn on builds or on a command that did not end.
        // Charging the turn stops it from spending the whole day the same way: `client-corpus`
        // took 474 minutes of one day in December 2026 for no result.
        let turn_ms = u64::try_from(now.millis() - began.millis()).unwrap_or(0);
        row.spent_ms = row
            .spent_ms
            .saturating_add(if gave { *cpu_ms } else { turn_ms });
        if cursor.is_some() {
            row.cursor.clone_from(cursor);
        }
    }
    let done = complete
        || (!row.rotation && ((*finished && !stopped) || row.budget_left_s() == Some(0.0)));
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
    note_failure(&mut row, request, complete);
    if complete || !failures.is_empty() || !cleared.is_empty() {
        native_repairs::record(conn, &mut row, target, failures, cleared, complete)?;
    }
    if done {
        if row.rotation {
            super::rotation::completed(conn, &row, *total, now)?;
        }
        row.spent_ms = 0;
        row.verified = Some(target.clone());
        row.passed_at = Some(now);
        row.due = next_due(&row, now);
        row.next_try = row.due;
        row.target = None;
        row.started = None;
    } else {
        row.next_try = now.plus_seconds(retry_wait(&owned, &row, *blocked, now));
        // An interruption resumes at the pinned commit. A rotation's failure needs another one.
        if *missing_manifest || (row.rotation && failed.is_some()) {
            row.target = None;
            row.started = None;
        }
    }
    save(conn, &row)
}

/// Records which check of the sweep last failed, and why an attempt that gave nothing did not finish.
fn note_failure(row: &mut Coverage, request: &Request, complete: bool) {
    let Request::Report {
        passed,
        found,
        failed,
        incomplete,
        stopped,
        repaired,
        ..
    } = request
    else {
        return;
    };
    if complete && failed.is_none() {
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
    if complete || passed.saturating_add(*found) > 0 || failed.is_some() {
        row.unfinished = None;
    } else if !stopped && let Some(reason) = incomplete {
        row.unfinished = Some(reason.chars().take(512).collect());
    }
}

/// Seconds until the unfinished sweep `row` is offered again. A sweep refused a tree may keep
/// one from another due sweep of `owned` that could take it, so the others ask before it does.
fn retry_wait(owned: &[Coverage], row: &Coverage, blocked: Option<Blocker>, now: Timestamp) -> f64 {
    let contested = blocked == Some(Blocker::NoTree)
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
/// assignment is progress. A stopped report without a listing found no spare tree: the sweep
/// was kept from running, so its standing stays.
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
        .filter(|r| r.paused.is_none())
        // Due sweeps take turns: the one whose last turn began longest ago goes first, and one
        // never claimed before any other. Among equals, prefer the earlier due time, then the
        // one eligible longest.
        .min_by_key(|r| (r.claimed, r.due, r.next_try))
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
            row.retry = native_repairs::to_retry(conn, &row)?;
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
/// A sweep whose pin went stale needs `master` itself, to take master's changes. A
/// rotation pins a promoted prefix of its own, and a pin this sweep has already verified would
/// verify nothing new.
fn shared_pin(
    row: &Coverage,
    owned: &[Coverage],
    now: Timestamp,
) -> Option<ignite_core::ids::Commit> {
    if row.rotation || row.stuck {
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

/// Whether the claim moves an interrupted host sweep from its pin to `master`, when `master` has
/// moved on. A pin is worth keeping only so that a sweep resumed soon after a stop finds its
/// products built, so it lasts [`SHARED_PIN_S`]. It loses nothing by moving: the sweep keeps its
/// place in the inventory, and a check that passed with the same inputs is reused from the cache.
/// The pin moves at once after an attempt that was `stuck` on it, or when master declares another
/// CPU share for the family, because the pin then keeps out a change that may let the sweep run.
/// A nightly rotation pins a promoted prefix, so only the day bound applies to it.
fn stale_pin(row: &Coverage, master: &ignite_core::ids::Commit, now: Timestamp) -> bool {
    let bound = if row.rotation { 86_400.0 } else { SHARED_PIN_S };
    !row.schedule.cloud
        && row.target.as_ref().is_some_and(|pin| pin != master)
        && ((!row.rotation && (row.stuck || row.pinned_share != row.schedule.cpu_minutes))
            || row.started.is_some_and(|at| now.seconds_since(at) >= bound))
}

/// Pauses the sweep of `family` on `platform` until `ticket` closes.
pub fn pause(
    conn: &Connection,
    family: &str,
    platform: ignite_core::config::Os,
    ticket: &ignite_core::ids::TicketId,
) -> Result<()> {
    for mut row in active(conn)? {
        if row.schedule.family == family && row.schedule.platform == platform {
            row.paused = Some(ticket.clone());
            save(conn, &row)?;
        }
    }
    Ok(())
}

/// Runs each paused sweep again once its ticket has closed. It starts a new count of attempts
/// without a result, on the current `master`.
pub fn resume(conn: &Connection, now: Timestamp) -> Result<()> {
    for mut row in active(conn)? {
        let Some(ticket) = &row.paused else { continue };
        let closed = crate::hub::tickets::load(conn, ticket.as_str())?
            .is_none_or(|ticket| ticket.status == ignite_core::protocol::tickets::Status::Closed);
        if closed {
            row.paused = None;
            row.fruitless = 0;
            row.fruitless_since = None;
            row.spent_ms = 0;
            row.target = None;
            row.started = None;
            row.due = now;
            row.next_try = now;
            save(conn, &row)?;
        }
    }
    Ok(())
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
