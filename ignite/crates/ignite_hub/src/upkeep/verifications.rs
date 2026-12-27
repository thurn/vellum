//! Keeping requests to verify a staging failure answerable, and filing the repairs they confirm.
//!
//! A cloud landing that sees a check fail at the `staging` tip asks the fleet to run that check
//! ([`crate::routes::checks::baseline`]) and waits for the answer. `staging` can move every few
//! minutes, sooner than a worker claims the request. Upkeep used to close such a request as
//! superseded, so on December 22 six of eight closed unanswered, and a failure that the fleet did
//! confirm was forgotten because the landing could only ask again at a newer tip.
//!
//! - **Repairs.** When a run recorded under a request fails a check it lists, upkeep files the
//!   check's repair without waiting for the landing to ask again.
//! - **Telling.** Several landings can share a request, and one that was released with
//!   `ignite release --hold-until <request>` is held until the request closes. Once the fleet
//!   answered every check a landing waits for, upkeep says so on the landing's ticket and ends
//!   that hold, so a landing never waits for the checks of another.
//! - **Moving.** An unclaimed request names the newest tip for as long as one of its landings'
//!   tickets is open, and closes with the last of them. The checks of a closed one are taken
//!   off it. A claimed request is left to its worker.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use ignite_core::config::Os;
use ignite_core::ids::{Commit, InputHash};
use ignite_core::protocol::hub::{BaselineFailure, ResultKey};
use ignite_core::protocol::tickets::{BatchRequest, Operation, Precondition, Status, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::{batch, tickets};

use super::filing::UPKEEP;
use super::freeze_holds::{self, HOLD_TICKET, unhold};
use super::{UpkeepReport, clearing};
use crate::routes::checks::baseline::{Request, RequestedCheck, VERIFICATION_KEY};
use crate::routes::checks::baseline::{file_repair, on_staging};
use crate::staging_landings::{StagingCheck, StagingRepo};

/// How long after a request closes upkeep still files the repairs its runs confirmed: a worker
/// closes it right after the run, often before the next pass.
const CLOSED_SECONDS: f64 = 3_600.0;

/// Files the repairs that requests confirmed, tells the landings whose checks are all answered,
/// then moves or closes the unclaimed requests. Also ends the holds on regression tickets whose
/// checks pass again ([`freeze_holds::passed`]).
/// Fetches `staging` only when there is a request or such a hold to look at.
pub(super) fn tend(
    conn: &mut Connection,
    staging: Option<&mut StagingCheck<'_>>,
    now: Timestamp,
    report: &mut UpkeepReport,
) -> Result<()> {
    let Some(staging) = staging else {
        return Ok(());
    };
    freeze_holds::passed::end(conn, staging, now)?;
    let requests = recent(conn, now)?;
    if requests.is_empty() {
        return Ok(());
    }
    let Some(tip) = staging.tip()? else {
        return Ok(());
    };
    let repo = staging.config();
    for id in requests {
        file_confirmed(conn, repo, &id, &tip, now, report)?;
        tell_answered(conn, repo, &id, &tip, now)?;
        follow(conn, repo, &id, &tip, now, report)?;
    }
    Ok(())
}

/// The requests that are open, claimed or closed within [`CLOSED_SECONDS`].
fn recent(conn: &Connection, now: Timestamp) -> Result<Vec<String>> {
    Ok(conn
        .prepare(&format!(
            "SELECT id FROM tickets
             WHERE (status != 'closed' OR closed_at >= ?2) AND created_by = ?1
               AND metadata ->> '$.{VERIFICATION_KEY}' IS NOT NULL
             ORDER BY created_at, id"
        ))?
        .query_map(
            params![UPKEEP.actor, now.plus_seconds(-CLOSED_SECONDS).to_string()],
            |row| row.get(0),
        )?
        .collect::<rusqlite::Result<_>>()?)
}

/// A check's newest fleet run under a request.
struct Run {
    outcome: String,
    machine: String,
    hash: InputHash,
    commit: Commit,
}

impl Run {
    /// Different inputs answer a request only if the fleet ran at the commit that the
    /// landing compared or a later one. The landing must then compare again at the tip.
    fn answers(
        &self,
        repo: &Path,
        key: &ResultKey,
        hashed_at: &Commit,
        tip: &Commit,
    ) -> Result<bool> {
        Ok(on_staging(repo, &self.commit, tip)?
            && (self.hash == key.hash || on_staging(repo, hashed_at, &self.commit)?))
    }
}

/// A poll with no exact result can still be answered by a run on newer inputs.
/// Without either, the hub need not fetch the branch to check a run's ancestry.
pub(crate) fn has_run(conn: &Connection, key: &ResultKey) -> Result<bool> {
    Ok(newest_run(conn, None, key)?.is_some())
}

/// Whether a previous request for this exact key got a run on newer inputs. A closed
/// request counts too. Only the run's own hash can establish a pass or a regression.
pub(crate) fn superseded(
    conn: &Connection,
    repo: &Path,
    report: &BaselineFailure,
    tip: &Commit,
) -> Result<bool> {
    let Some(run) = newest_run(conn, None, &report.key)? else {
        return Ok(false);
    };
    Ok(run.hash != report.key.hash
        && matches!(run.outcome.as_str(), "pass" | "fail")
        && run.answers(repo, &report.key, &report.baseline, tip)?)
}

/// The newest fleet result under request `id`, or across requests that listed `key` when a
/// landing asks again. Match the requested hash on the ticket, since the result may have
/// another hash by the time the worker runs the check.
fn newest_run(conn: &Connection, id: Option<&str>, key: &ResultKey) -> Result<Option<Run>> {
    let row = conn
        .query_row(
            "SELECT r.outcome, r.machine, r.hash, b.commit_sha
             FROM results r JOIN records b ON b.id = r.record AND b.machine = r.machine
             JOIN tickets t ON t.id = b.ticket
             WHERE r.check_name = ?1 AND r.platform = ?2 AND b.verb = 'test'
               AND t.created_by = ?5
               AND (b.ticket = ?3 OR (?3 IS NULL AND EXISTS (
                   SELECT 1 FROM json_each(t.metadata, ?6) c
                   WHERE c.value ->> '$.key.check' = ?1
                     AND coalesce(c.value ->> '$.key.platform', '') = ?2
                     AND c.value ->> '$.key.hash' = ?7
               )))
               AND b.family = ?4 AND b.commit_sha IS NOT NULL AND r.machine NOT GLOB 'cloud-*'
             ORDER BY r.at DESC, r.record DESC LIMIT 1",
            params![
                key.check.as_str(),
                key.platform.map_or("", Os::as_str),
                id,
                key.check.family(),
                UPKEEP.actor,
                format!("$.{VERIFICATION_KEY}.checks"),
                key.hash.as_str(),
            ],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            },
        )
        .optional()?;
    let Some((outcome, machine, hash, commit)) = row else {
        return Ok(None);
    };
    // A run whose commit or hash can't be read proves nothing about `staging`.
    let (Ok(hash), Ok(commit)) = (hash.parse(), commit.parse()) else {
        return Ok(None);
    };
    Ok(Some(Run {
        outcome,
        machine,
        hash,
        commit,
    }))
}

/// Files the repair of each check of the request `id` whose newest fleet run failed at a commit
/// of `staging`, and records it on the request so that a later pass files nothing.
fn file_confirmed(
    conn: &mut Connection,
    repo: &StagingRepo,
    id: &str,
    tip: &Commit,
    now: Timestamp,
    report: &mut UpkeepReport,
) -> Result<()> {
    let Some((ticket, mut request)) = load(conn, id)? else {
        return Ok(());
    };
    let mut filed = false;
    for check in &mut request.checks {
        if check.repair.is_some() {
            continue;
        }
        let Some(run) = newest_run(conn, Some(id), &check.key)?.filter(|run| run.outcome == "fail")
        else {
            continue;
        };
        if !on_staging(&repo.repo, &run.commit, tip)? {
            continue;
        }
        let failure = BaselineFailure {
            baseline: run.commit,
            key: ResultKey {
                hash: run.hash,
                ..check.key.clone()
            },
            candidate_hash: check.candidate_hash.clone(),
            superseded: false,
            waiting: None,
        };
        if let Some(repair) = file_repair(conn, repo.into(), &failure, Some(&run.machine), now)? {
            report.tickets_filed.push(repair.to_string());
            check.repair = Some(repair);
            filed = true;
        }
    }
    if filed {
        clearing::apply(conn, &ticket, vec![request.update(id)], now)?;
    }
    Ok(())
}

/// Tells each landing that waits for the open request `id` once the fleet answered every check
/// it waits for, and ends its hold on the request. The landing's retry still has to find each
/// result under its own input hash.
fn tell_answered(
    conn: &mut Connection,
    repo: &StagingRepo,
    id: &str,
    tip: &Commit,
    now: Timestamp,
) -> Result<()> {
    let landings = load(conn, id)?.map_or_else(Vec::new, |(_, request)| request.landings());
    for landing in landings {
        let Some((ticket, mut request)) = load(conn, id)? else {
            return Ok(());
        };
        // Closing the request ends every hold on it (`freeze_holds::sync`).
        if ticket.status == Status::Closed {
            return Ok(());
        }
        if request.told.contains(&landing) {
            continue;
        }
        let Some(waiting) = tickets::load(conn, &landing)?.filter(|t| t.status != Status::Closed)
        else {
            continue;
        };
        let mut results = Vec::new();
        for check in request.checks_of(&landing) {
            let Some(found) = answer(conn, repo, id, &request, check, tip)? else {
                results.clear();
                break;
            };
            results.push(found);
        }
        if results.is_empty() {
            continue;
        }
        let held = waiting.metadata.get(HOLD_TICKET).and_then(Value::as_str) == Some(id);
        let ending = if held {
            format!(", so the hold from `ignite release --hold-until {id}` ended")
        } else {
            String::new()
        };
        let mut ops = vec![Operation::Comment {
            id: landing.clone(),
            text: format!(
                "The fleet answered every check this landing waits for in {id}{ending}: {}. A \
                 landing that is still running goes on by itself. Otherwise run `ignite land` \
                 again.",
                results.join(", ")
            ),
        }];
        if held {
            ops.push(unhold(landing.clone(), true, HOLD_TICKET));
        }
        request.told.insert(landing);
        ops.push(request.update(id));
        let versions = [&ticket, &waiting].map(|ticket| Precondition::Version {
            id: ticket.id.clone(),
            version: ticket.version,
        });
        // A ticket that changed meanwhile is looked at again on the next pass.
        let batch = BatchRequest {
            preconditions: versions.into(),
            ops,
        };
        batch::apply(conn, &batch, UPKEEP.actor, UPKEEP.machine, now)?;
    }
    Ok(())
}

/// What the fleet found for `check` under the request `id`, in words, or `None` while no run
/// answers it. A run answers a check when it passed or failed with the listed input hash, or at
/// the staging commit where that hash was computed or a newer one. Two landings can list one
/// check at one commit with different hashes, and one run there answers both: each landing then
/// compares the check again and needs the repair, or a result under its own hash, to go on.
fn answer(
    conn: &Connection,
    repo: &StagingRepo,
    id: &str,
    request: &Request,
    check: &RequestedCheck,
    tip: &Commit,
) -> Result<Option<String>> {
    let Some(run) = newest_run(conn, Some(id), &check.key)? else {
        return Ok(None);
    };
    let hashed_at = check.hashed_at.as_ref().unwrap_or(&request.baseline);
    if !run.answers(&repo.repo, &check.key, hashed_at, tip)? {
        return Ok(None);
    }
    let name = &check.key.check;
    Ok(match run.outcome.as_str() {
        "pass" => Some(format!("`{name}` passed")),
        "fail" => Some(check.repair.as_ref().map_or_else(
            || format!("`{name}` failed"),
            |repair| format!("`{name}` failed, and {repair} repairs it"),
        )),
        _ => None,
    })
}

/// Moves the unclaimed request `id` to `tip`, or closes it when the tickets of all its landings
/// have closed.
fn follow(
    conn: &mut Connection,
    repo: &StagingRepo,
    id: &str,
    tip: &Commit,
    now: Timestamp,
    report: &mut UpkeepReport,
) -> Result<()> {
    let Some((ticket, mut request)) = load(conn, id)? else {
        return Ok(());
    };
    if ticket.status != Status::Open {
        return Ok(());
    }
    let landings = request.landings();
    let mut closed = Vec::new();
    for landing in &landings {
        if tickets::load(conn, landing)?.is_none_or(|landing| landing.status == Status::Closed) {
            closed.push(landing.as_str());
        }
    }
    let waits = closed
        .iter()
        .fold(true, |_, landing| request.drop_landing(landing));
    if !waits {
        let close = Operation::Close {
            id: id.to_owned(),
            reason: format!(
                "{}, whose cloud landings waited for this request, closed before a worker \
                 claimed it.",
                closed.join(" and ")
            ),
            include_ready: false,
        };
        if clearing::apply(conn, &ticket, vec![close], now)? {
            report.tickets_closed.push(id.to_owned());
        }
        return Ok(());
    }
    // A landing may have reported at a newer tip than the one this pass fetched.
    let moved = !on_staging(&repo.repo, tip, &request.baseline)? && request.move_to(tip);
    if moved || !closed.is_empty() {
        clearing::apply(conn, &ticket, vec![request.update(id)], now)?;
    }
    Ok(())
}

fn load(conn: &Connection, id: &str) -> Result<Option<(Ticket, Request)>> {
    Ok(tickets::load(conn, id)?.and_then(|ticket| {
        let request = Request::of(&ticket)?;
        Some((ticket, request))
    }))
}

#[cfg(test)]
#[path = "verifications_tests.rs"]
mod tests;
