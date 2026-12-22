//! Regression tickets use the newest verified tip to determine whether every check has passed.
//! Unlike faults that can appear and disappear between sightings, a verified fix needs no
//! waiting period. The same decision governs upkeep, dispatch and releases.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use serde_json::{Value, json};

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::protocol::tickets::{BatchRequest, Operation, Status, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::{fleet, tickets, tip_coverage, tips};
use ignite_store::{Result, StoreError};

use super::super::clearing::{CLOSE_PREFIX, NOTED_KEY, meta};
use super::super::filing::{CLEARED_SINCE_KEY, UPKEEP};
use super::ADDED_KEY;

/// Which claim and set of failing checks have already been told the fix passed.
const TOLD_KEY: &str = "ignite_regression_clear_noted";

struct Check {
    name: String,
    platform: Option<String>,
    off: bool,
}

/// Proof that the active checks on a regression ticket have passed.
pub struct Passing {
    tip: String,
    verified: String,
    since: Timestamp,
    checks: Vec<Check>,
    passes: Option<Vec<ResultKey>>,
}

fn since(conn: &Connection, ticket: &Ticket) -> Result<Timestamp> {
    let since = ticket
        .metadata
        .get(ADDED_KEY)
        .and_then(Value::as_str)
        .and_then(|at| Timestamp::parse(at).ok())
        .map_or(ticket.created_at, |at| at.max(ticket.created_at));
    Ok(tickets::history(conn, ticket.id.as_str())?
        .iter()
        .filter(|row| row.change.get("status") == Some(&json!([Status::Closed, Status::Open])))
        .map(|row| row.at)
        .fold(since, Timestamp::max))
}

fn matching_pass<'a>(check: &Check, passes: &'a [ResultKey]) -> Option<&'a ResultKey> {
    passes.iter().find(|key| {
        key.check.as_str() == check.name
            && check
                .platform
                .as_deref()
                .is_none_or(|platform| platform == key.platform.map(Os::as_str).unwrap_or_default())
    })
}

/// Proof that every check on `ticket` passed, which lets the hub close it. A switched-off check
/// never runs at a tip, so it has no pass and keeps its ticket open until a landing passes the
/// check in its gate and switches it on, or retires it.
pub fn passing(conn: &Connection, ticket: &Ticket) -> Result<Option<Passing>> {
    Ok(passing_ignoring_off(conn, ticket)?
        .filter(|proof| !proof.checks.iter().any(|check| check.off)))
}

/// Proof that every switched-on check on `ticket` passed, counting a switched-off one as passing.
/// It says whether the ticket still holds `master` back, which an off check does not, but it is
/// no reason to close the ticket (see [`passing`]). A recorded platform needs an actual
/// pass there. Older tips without individual results can still settle portable checks
/// and legacy rows, except where platform verification was deferred.
pub fn passing_ignoring_off(conn: &Connection, ticket: &Ticket) -> Result<Option<Passing>> {
    let mut rows = conn.prepare(
        "SELECT r.check_name, r.platform, coalesce(c.state = 'off', false)
         FROM regressions r LEFT JOIN checks c ON c.name = r.check_name
         WHERE r.ticket = ?1 AND r.state IN (?2, ?3) ORDER BY r.check_name",
    )?;
    let mut checks = rows
        .query_map(
            params![ticket.id.as_str(), tips::OPEN, tips::REOPENED],
            |row| {
                Ok(Check {
                    name: row.get(0)?,
                    platform: row.get(1)?,
                    off: row.get(2)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if checks.is_empty() {
        return Ok(None);
    }
    let since = since(conn, ticket)?;
    let tip: Option<(String, String, Option<String>)> = conn
        .query_row(
            "SELECT commit_sha, verified, regression_passes FROM tips
         WHERE state = 'verified' AND seen > ?1 ORDER BY seen DESC, commit_sha DESC LIMIT 1",
            [since.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((tip, verified, passes)) = tip else {
        return Ok(None);
    };
    let passes = passes
        .map(|raw| serde_json::from_str::<Vec<ResultKey>>(&raw))
        .transpose()
        .map_err(|error| StoreError::Invalid(error.to_string()))?;
    // Only a legacy NULL uses the ticket's OS. A repair can run on a different OS.
    let needs_result = checks
        .iter()
        .any(|check| !check.off && check.platform.as_deref().is_some_and(|os| !os.is_empty()));
    if let Some(os) = ticket.needs_os {
        for check in &mut checks {
            check.platform.get_or_insert_with(|| os.as_str().to_owned());
        }
    }
    let all_pass = if let Some(passes) = &passes {
        checks
            .iter()
            .all(|check| check.off || matching_pass(check, passes).is_some())
    } else if needs_result {
        false
    } else {
        let coverage = tip_coverage::platforms(conn)?;
        checks.iter().all(|check| {
            check.off
                || !coverage.iter().any(|(os, status)| {
                    status.deferred.is_some()
                        && check
                            .platform
                            .as_deref()
                            .is_none_or(|platform| platform == os.as_str())
                })
        })
    };
    Ok(all_pass.then_some(Passing {
        tip,
        verified,
        since,
        checks,
        passes,
    }))
}

impl Passing {
    fn reason(&self, conn: &Connection) -> Result<String> {
        let names: Vec<_> = self
            .checks
            .iter()
            .map(|check| check.name.as_str())
            .collect();
        let mut reason = format!(
            "all regression checks passed at verified tip {} ({}).",
            self.tip,
            names.join(", ")
        );
        for check in &self.checks {
            if check.off {
                let _ = write!(
                    reason,
                    " {} counts as passing because it is switched off.",
                    check.name
                );
            } else if let Some(key) = self
                .passes
                .as_deref()
                .and_then(|passes| matching_pass(check, passes))
                && let Some(landing) = self.landing(conn, key)?
            {
                let _ = write!(
                    reason,
                    " {} has a passing result from landing {landing}.",
                    check.name
                );
            }
        }
        Ok(reason)
    }

    fn landing(&self, conn: &Connection, key: &ResultKey) -> Result<Option<String>> {
        let commit: Option<String> = conn
            .query_row(
                "SELECT r.commit_sha FROM results p JOIN records r ON r.id = p.record
             WHERE p.check_name = ?1 AND p.hash = ?2 AND p.platform = ?3
               AND p.outcome = 'pass' AND p.at >= ?4 AND p.at <= ?5
               AND r.commit_sha IS NOT NULL",
                params![
                    key.check.as_str(),
                    key.hash.as_str(),
                    key.platform.map(Os::as_str).unwrap_or_default(),
                    self.since.to_string(),
                    self.verified
                ],
                |row| row.get(0),
            )
            .optional()?;
        let Some(commit) = commit else {
            return Ok(None);
        };
        let commit = commit
            .parse::<Commit>()
            .map_err(|error| StoreError::Invalid(format!("commit {commit}: {error}")))?;
        Ok(tips::landed_commits(conn, &[commit])?
            .first()
            .map(|landing| format!("{} ({})", landing.ticket, landing.commit)))
    }

    /// Close an unheld ticket (including one just released) and mark its checks fixed in the
    /// same transaction. A queued reservation is dropped with the ticket.
    pub fn close(self, tx: &mut Transaction<'_>, ticket: &Ticket, now: Timestamp) -> Result<()> {
        let reason = self.reason(tx)?;
        let id = ticket.id.as_str();
        apply(
            tx,
            vec![
                meta(
                    id,
                    BTreeMap::new(),
                    &[CLEARED_SINCE_KEY, NOTED_KEY, TOLD_KEY],
                ),
                Operation::Close {
                    id: id.to_owned(),
                    reason: format!("{CLOSE_PREFIX} {reason}"),
                    include_ready: false,
                },
            ],
            now,
        )?;
        self.mark_fixed(tx)?;
        fleet::release_reservation(tx, id)?;
        Ok(())
    }

    /// Records each check as fixed when its holder closes the ticket after verification.
    pub fn mark_fixed(self, conn: &Connection) -> Result<()> {
        for check in self.checks {
            tips::regression_fixed(conn, &check.name)?;
        }
        Ok(())
    }

    fn tell(&self, tx: &mut Transaction<'_>, ticket: &Ticket, now: Timestamp) -> Result<()> {
        let claim = json!([ticket.assignee, ticket.claimed_at, self.since]);
        if ticket.metadata.get(TOLD_KEY) == Some(&claim) {
            return Ok(());
        }
        let id = ticket.id.as_str();
        let last: u32 = tx.query_row(
            "SELECT coalesce(max(n), 0) FROM comments WHERE ticket = ?1",
            [id],
            |row| row.get(0),
        )?;
        let reason = self.reason(tx)?;
        apply(
            tx,
            vec![
                Operation::Comment {
                    id: id.to_owned(),
                    text: format!(
                        "Ignite verified that {reason} Land your work if it is still needed, \
                              or run `ignite close`."
                    ),
                },
                meta(
                    id,
                    BTreeMap::from([(TOLD_KEY, claim), ("tell", json!(last + 1))]),
                    &[],
                ),
            ],
            now,
        )
    }
}

fn apply(tx: &mut Transaction<'_>, ops: Vec<Operation>, now: Timestamp) -> Result<()> {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    match batch::apply_in(tx, &request, UPKEEP.actor, UPKEEP.machine, now)? {
        BatchOutcome::Applied(_) => Ok(()),
        BatchOutcome::Conflict(conflict) => Err(StoreError::Rejected(format!(
            "settling a regression conflicted at operation {}",
            conflict.failed
        ))),
    }
}

/// Tells holders of verified regressions and closes those that nobody holds. Rechecks the
/// verdict under the same write lock as the changes to avoid racing a claim or another check
/// being added to the ticket.
pub fn settle(conn: &mut Connection, now: Timestamp) -> Result<Vec<String>> {
    let ids: BTreeSet<_> = tips::open_regressions(conn)?
        .into_iter()
        .map(|(_, id)| id)
        .collect();
    let mut closed = Vec::new();
    for id in ids {
        let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let Some(ticket) =
            tickets::load(&tx, &id)?.filter(|ticket| ticket.status != Status::Closed)
        else {
            continue;
        };
        let Some(proof) = passing(&tx, &ticket)? else {
            // Tickets filed before the hub learned which hosts can run the check
            // must also be available to those hosts without another failure report.
            if ticket.assignee.is_none()
                && let Some(op) = super::routing::refresh(&tx, &ticket)?
            {
                apply(&mut tx, vec![op], now)?;
                tx.commit()?;
            }
            continue;
        };
        if ticket.assignee.is_some() {
            proof.tell(&mut tx, &ticket, now)?;
        } else {
            proof.close(&mut tx, &ticket, now)?;
            closed.push(id);
        }
        tx.commit()?;
    }
    Ok(closed)
}

/// Refuses closing a regression ticket without a landed fix while the latest tip still lists one
/// of its checks among its failures under a key that `closer_machine` never ran, unless a newer
/// landed commit already has a passing result for that check.
///
/// On 2026-12-13 a worker on another machine computed a different input hash for a failing check on
/// the same commit, saw it pass there, and closed the regression as not reproducible while the
/// latest tip still listed the check as failing under the original key. On 2026-12-14 a fix landed
/// under another ticket while the failing tip's verification round was still running, so workers
/// who verified the pass on that newer landed commit were refused because the newer commit had not
/// entered `tips` yet.
pub fn close_refusal(
    conn: &Connection,
    ticket: &str,
    closer_machine: &str,
) -> Result<Option<String>> {
    let resolved =
        tickets::resolve(conn, ticket)?.map_or_else(|| ticket.to_owned(), |id| id.to_string());
    let landed: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT landed_at, landed FROM tickets WHERE id = ?1",
            [resolved.as_str()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if landed.is_some_and(|(at, work)| at.is_some() || work.is_some()) {
        return Ok(None);
    }
    let mut reg_stmt = conn.prepare_cached(
        "SELECT check_name FROM regressions
         WHERE ticket = ?1 AND state NOT IN ('fixed', 'retired')",
    )?;
    let active: BTreeSet<String> = reg_stmt
        .query_map([resolved.as_str()], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    if active.is_empty() {
        return Ok(None);
    }
    let latest: Option<(String, String, String, Option<String>)> = conn
        .query_row(
            "SELECT commit_sha, seen, state,
                    coalesce(json_extract(failure, '$.checks'), observed_failures)
             FROM tips
             ORDER BY seen DESC, commit_sha DESC
             LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((commit, tip_seen, state, Some(checks_json))) = latest else {
        return Ok(None);
    };
    if state == "verified" {
        return Ok(None);
    }
    let keys: Vec<ignite_core::protocol::hub::ResultKey> = serde_json::from_str(&checks_json)
        .map_err(|error| StoreError::Invalid(format!("tip failures on {commit}: {error}")))?;
    let mut result_stmt = conn.prepare_cached(
        "SELECT outcome, machine FROM results
         WHERE check_name = ?1 AND hash = ?2 AND platform = ?3",
    )?;
    let mut unrun = Vec::new();
    for key in keys {
        if !active.contains(key.check.as_str()) {
            continue;
        }
        let platform = key.platform.map_or("", ignite_core::config::Os::as_str);
        let stored: Option<(String, String)> = result_stmt
            .query_row(
                rusqlite::params![key.check.as_str(), key.hash.as_str(), platform],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        match stored {
            Some((outcome, _)) if outcome == "pass" => {}
            Some((_, machine)) if machine == closer_machine => {}
            other => {
                if passed_on_newer_landing(conn, key.check.as_str(), platform, &commit, &tip_seen)?
                {
                    continue;
                }
                let hash = key.hash.as_str();
                let short = &hash[..hash.len().min(12)];
                let by = other.map_or_else(|| "unknown machine".to_owned(), |(_, machine)| machine);
                unrun.push(format!("{} (key {short}, stored by {by})", key.check));
            }
        }
    }
    if unrun.is_empty() {
        return Ok(None);
    }
    let short_commit = &commit[..commit.len().min(9)];
    Ok(Some(format!(
        "{resolved} cannot be closed without a landed fix while the latest tip {short_commit} \
         still lists failing checks under keys {closer_machine} never ran: {}. If `ignite test` \
         passed here, this machine computed a different input hash than the tip; check why the \
         key differed, or give the ticket back with `ignite release -m <note>`.",
        unrun.join(", ")
    )))
}

/// Returns whether `check` on `platform` already has a passing result from a landing accepted
/// after `tip_seen` (excluding `tip_commit` itself).
///
/// Covers both commit-linked runs (such as `ignite test` on a newer landed commit recorded in
/// `candidate_receipts` or `tickets.landed`) and landing-gate runs (`verb = 'land'`, whose
/// `records.commit_sha` is null) for a ticket that landed after `tip_seen`.
pub(in crate::upkeep) fn passed_on_newer_landing(
    conn: &Connection,
    check: &str,
    platform: &str,
    tip_commit: &str,
    tip_seen: &str,
) -> Result<bool> {
    let mut stmt = conn.prepare_cached(
        "SELECT 1
         FROM results p
         JOIN records r ON r.id = p.record
         WHERE p.check_name = ?1
           AND p.platform = ?2
           AND p.outcome = 'pass'
           AND (
               (
                   r.commit_sha IS NOT NULL
                   AND r.commit_sha != ?3
                   AND (
                       EXISTS (
                           SELECT 1 FROM candidate_receipts cr
                           WHERE cr.commit_sha = r.commit_sha
                             AND cr.accepted_at > ?4
                       )
                       OR EXISTS (
                           SELECT 1 FROM tickets t, json_each(t.landed, '$.commits') AS c
                           WHERE t.landed IS NOT NULL
                             AND t.landed_at > ?4
                             AND c.value = r.commit_sha
                       )
                   )
               )
               OR (
                   r.verb = 'land'
                   AND r.ticket IS NOT NULL
                   AND EXISTS (
                       SELECT 1 FROM tickets t
                       WHERE t.id = r.ticket
                         AND t.landed IS NOT NULL
                         AND t.landed_at > ?4
                         AND NOT EXISTS (
                             SELECT 1 FROM json_each(t.landed, '$.commits') AS c
                             WHERE c.value = ?3
                         )
                   )
               )
           )
         LIMIT 1",
    )?;
    Ok(stmt.exists(params![check, platform, tip_commit, tip_seen])?)
}

/// Refuses a worker close (`ignite close`) if either a landings freeze or an unrun failing tip key
/// holds `ticket` open.
pub fn worker_close_refusal(
    conn: &Connection,
    ticket: &str,
    closer_machine: &str,
) -> Result<Option<String>> {
    if let Some(refusal) = crate::upkeep::freeze::close_refusal(conn, ticket)? {
        return Ok(Some(refusal));
    }
    close_refusal(conn, ticket, closer_machine)
}

#[cfg(test)]
#[path = "resolution_tests.rs"]
mod tests;
