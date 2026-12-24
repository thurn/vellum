//! Ending a hold on a regression ticket once the checks that stopped the held landing pass.
//!
//! One regression ticket can hold several failing checks, and another ticket can land the fix of
//! one of them first. A hold from `ignite release --hold-until <regression ticket>` used to end
//! only when that ticket closed. On December 23, 2026 a finished ticket was held for one check at
//! 6:20 PM Pacific, a landing fixed that check at 7:03 PM, and the hold ended at 1:27 AM, once
//! the regression ticket's nine other checks were fixed too.
//!
//! - **Recording.** A landing that only failures on `staging` refuse asks the fleet to verify
//!   them, so the hub already knows which checks stopped it: the last request that lists the
//!   landing ([`Request`]). [`stopped_by`] keeps those that are on the regression ticket, each
//!   with the `staging` commit it was seen failing at. With none, the hold ends only when the
//!   ticket closes.
//! - **Ending.** [`end`] ends the hold when each recorded check has passed at a `staging` commit
//!   that descends from the one where it failed, and did not fail again at that commit or a later
//!   one. The start is the failing commit and not the tip at the release, because a fix can
//!   land between the two, and a pass that is already cached is not recorded again.

use std::collections::BTreeSet;

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Precondition, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{tickets, tips};

use super::super::filing::UPKEEP;
use super::{HOLD_TICKET, unhold};
use crate::routes::checks::baseline::{Request, VERIFICATION_KEY, on_staging};
use crate::staging_landings::{StagingCheck, StagingRepo};

/// The ticket metadata key of the checks a hold until a ticket closes also waits for. Its value
/// is a [`Mark`].
pub const HOLD_CHECKS: &str = "hold_checks";

/// How many of a check's newest passes, and of its newest failures, one pass of upkeep compares
/// with `staging`. Each takes up to three `git` calls.
const RUNS: u32 = 20;

/// A check that stopped the held landing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoppedBy {
    pub check: CheckName,
    pub platform: Option<Os>,
    /// The `staging` commit where the landing saw it fail.
    pub failed_at: Commit,
}

/// The value of [`HOLD_CHECKS`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mark {
    /// The ticket the hold names. The mark says nothing about a later hold on another ticket.
    pub blocker: TicketId,
    pub checks: Vec<StoppedBy>,
}

/// The checks on the regression ticket `blocker` that stopped the last refused landing of
/// `held`. Empty when `blocker` is no regression ticket or the hub knows of none.
pub(super) fn stopped_by(
    conn: &Connection,
    held: &TicketId,
    blocker: &TicketId,
) -> Result<Vec<StoppedBy>> {
    let on_blocker: BTreeSet<String> = conn
        .prepare("SELECT check_name FROM regressions WHERE ticket = ?1 AND state IN (?2, ?3)")?
        .query_map(
            params![blocker.as_str(), tips::OPEN, tips::REOPENED],
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<_>>()?;
    if on_blocker.is_empty() {
        return Ok(Vec::new());
    }
    // A landing never waits for two open requests, so an open one is its last.
    let requests: Vec<String> = conn
        .prepare(&format!(
            "SELECT id FROM tickets
             WHERE created_by = ?1 AND instr(metadata ->> '$.{VERIFICATION_KEY}', ?2) > 0
             ORDER BY status = 'closed', closed_at DESC, created_at DESC"
        ))?
        .query_map(params![UPKEEP.actor, held.as_str()], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    for id in requests {
        let Some(request) = tickets::load(conn, &id)?.and_then(|ticket| Request::of(&ticket))
        else {
            continue;
        };
        let mut listed = request.checks_of(held.as_str()).peekable();
        if listed.peek().is_none() {
            continue;
        }
        return Ok(listed
            .filter(|check| on_blocker.contains(check.key.check.as_str()))
            .map(|check| StoppedBy {
                check: check.key.check.clone(),
                platform: check.key.platform,
                failed_at: check
                    .hashed_at
                    .as_ref()
                    .unwrap_or(&request.baseline)
                    .clone(),
            })
            .collect());
    }
    Ok(Vec::new())
}

/// Ends each hold until a ticket closes whose recorded checks have all passed on `staging`, and
/// returns how many it ended. Fetches `staging` only when such a hold exists.
pub(in crate::upkeep) fn end(
    conn: &mut Connection,
    staging: &mut StagingCheck<'_>,
    now: Timestamp,
) -> Result<usize> {
    let ids: Vec<String> = conn
        .prepare(&format!(
            "SELECT id FROM tickets WHERE status = 'open' AND defer_until >= ?1
               AND metadata ->> '$.{HOLD_CHECKS}' IS NOT NULL ORDER BY id"
        ))?
        .query_map([now.to_string()], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut ended = 0;
    for id in ids {
        let Some(ticket) = tickets::load(conn, &id)? else {
            continue;
        };
        let Some(mark) = mark(&ticket) else {
            continue;
        };
        let Some(tip) = staging.tip()? else {
            return Ok(ended);
        };
        let mut passed = Vec::new();
        for stopped in &mark.checks {
            let Some(commit) = passed_at(conn, staging.config(), stopped, &tip)? else {
                break;
            };
            passed.push(format!("`{}` passed at {commit}", stopped.check));
        }
        if passed.len() < mark.checks.len() {
            continue;
        }
        let blocker = &mark.blocker;
        let batch = BatchRequest {
            // A ticket that changed meanwhile is looked at again on the next pass.
            preconditions: vec![Precondition::Version {
                id: ticket.id.clone(),
                version: ticket.version,
            }],
            ops: vec![
                Operation::Comment {
                    id: id.clone(),
                    text: format!(
                        "Every check of {blocker} that stopped this landing now passes on \
                         staging, so the hold from `ignite release --hold-until {blocker}` \
                         ended: {}. Run `ignite land` again.",
                        passed.join(", ")
                    ),
                },
                unhold(id, true, HOLD_TICKET),
            ],
        };
        let outcome = batch::apply(conn, &batch, UPKEEP.actor, UPKEEP.machine, now)?;
        ended += usize::from(matches!(outcome, BatchOutcome::Applied(_)));
    }
    Ok(ended)
}

/// The checks `ticket`'s hold waits for, when the hold in force is the one that recorded them.
fn mark(ticket: &Ticket) -> Option<Mark> {
    let mark: Mark = serde_json::from_value(ticket.metadata.get(HOLD_CHECKS)?.clone()).ok()?;
    let held_for = ticket.metadata.get(HOLD_TICKET)?.as_str()?;
    (held_for == mark.blocker.as_str() && !mark.checks.is_empty()).then_some(mark)
}

/// The metadata that records `checks` for a hold on `blocker`.
pub(super) fn to_value(blocker: &TicketId, checks: &[StoppedBy]) -> serde_json::Value {
    json!(Mark {
        blocker: blocker.clone(),
        checks: checks.to_vec(),
    })
}

/// A commit of `staging`, which ends at `tip`, where `stopped` passed after it was seen failing,
/// unless it failed there again or at a later commit.
fn passed_at(
    conn: &Connection,
    repo: &StagingRepo,
    stopped: &StoppedBy,
    tip: &Commit,
) -> Result<Option<Commit>> {
    let later = |runs: Vec<(Commit, String)>| -> Result<Vec<(Commit, String)>> {
        let mut found: Vec<(Commit, String)> = Vec::new();
        for (commit, at) in runs {
            // The runs come newest first, so the first one at a commit is its newest.
            if commit != stopped.failed_at
                && !found.iter().any(|(known, _)| *known == commit)
                && on_staging(&repo.repo, &stopped.failed_at, &commit)?
                && on_staging(&repo.repo, &commit, tip)?
            {
                found.push((commit, at));
            }
        }
        Ok(found)
    };
    let passes = later(runs(conn, stopped, "pass")?)?;
    if passes.is_empty() {
        return Ok(None);
    }
    let failures = later(runs(conn, stopped, "fail")?)?;
    'passes: for (commit, at) in passes {
        for (failed, failed_at) in &failures {
            if (*failed == commit && *failed_at > at)
                || (*failed != commit && on_staging(&repo.repo, &commit, failed)?)
            {
                continue 'passes;
            }
        }
        return Ok(Some(commit));
    }
    Ok(None)
}

/// The commits and times of the newest fleet runs of `stopped` with `outcome` that say something
/// about a commit. A run in a worker's tree can include edits that its commit does not have, so
/// only these count:
///
/// - runs of a landing or of tip verification, and runs under a request to verify `staging`,
///   which all check out the commit they name;
/// - a pass under a ticket that landed afterwards, which counts at the landing's last commit. The
///   landing pushes a rebased copy of the commits its gate ran on, and the rebased commit's gate
///   takes the pass from the result cache without a new record.
fn runs(conn: &Connection, stopped: &StoppedBy, outcome: &str) -> Result<Vec<(Commit, String)>> {
    let rows: Vec<(String, String)> = conn
        .prepare_cached(&format!(
            "SELECT commit_sha, at FROM (
               SELECT CASE
                   WHEN r.outcome = 'pass' AND t.landed_at >= r.at
                     THEN t.landed ->> '$.commits[#-1]'
                   WHEN b.verb IN ('land', 'replay', 'tip')
                     OR (b.verb = 'test' AND t.created_by = ?4
                         AND t.metadata ->> '$.{VERIFICATION_KEY}' IS NOT NULL)
                     THEN b.commit_sha
                 END AS commit_sha, r.at AS at
               FROM results r JOIN records b ON b.id = r.record AND b.machine = r.machine
                 LEFT JOIN tickets t ON t.id = b.ticket
               WHERE r.check_name = ?1 AND r.platform = ?2 AND r.outcome = ?3
                 AND r.machine NOT GLOB 'cloud-*')
             WHERE commit_sha IS NOT NULL ORDER BY at DESC LIMIT {RUNS}"
        ))?
        .query_map(
            params![
                stopped.check.as_str(),
                stopped.platform.map_or("", Os::as_str),
                outcome,
                UPKEEP.actor,
            ],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?
        .collect::<rusqlite::Result<_>>()?;
    // A commit that can't be read proves nothing about `staging`.
    Ok(rows
        .into_iter()
        .filter_map(|(commit, at)| Some((commit.parse().ok()?, at)))
        .collect())
}

#[cfg(test)]
#[path = "passed_tests.rs"]
mod tests;
