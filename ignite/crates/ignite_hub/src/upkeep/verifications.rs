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
//! - **Moving.** An unclaimed request names the newest tip for as long as its landing's ticket
//!   is open, and closes with that ticket. A claimed request is left to its worker.

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::config::Os;
use ignite_core::ids::{Commit, InputHash};
use ignite_core::protocol::hub::{BaselineFailure, ResultKey};
use ignite_core::protocol::tickets::{Operation, Status, Ticket};
use ignite_core::time::Timestamp;
use ignite_store::Result;
use ignite_store::hub::tickets;

use super::filing::UPKEEP;
use super::{UpkeepReport, clearing};
use crate::routes::checks::baseline::{Request, RequestedCheck, VERIFICATION_KEY};
use crate::routes::checks::baseline::{file_repair, on_staging};
use crate::staging_landings::{StagingCheck, StagingRepo};

/// How long after a request closes upkeep still files the repairs its runs confirmed: a worker
/// closes it right after the run, often before the next pass.
const CLOSED_SECONDS: f64 = 3_600.0;

/// Files the repairs that requests confirmed, then moves or closes the unclaimed requests.
/// Fetches `staging` only when there is a request to look at.
pub(super) fn tend(
    conn: &mut Connection,
    staging: Option<&mut StagingCheck<'_>>,
    now: Timestamp,
    report: &mut UpkeepReport,
) -> Result<()> {
    let requests = recent(conn, now)?;
    let Some(staging) = staging.filter(|_| !requests.is_empty()) else {
        return Ok(());
    };
    let Some(tip) = staging.tip()? else {
        return Ok(());
    };
    let repo = staging.config();
    for id in requests {
        file_confirmed(conn, repo, &id, &tip, now, report)?;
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
    failed: bool,
    machine: String,
    hash: InputHash,
    commit: Commit,
}

/// The newest result a fleet machine recorded for `check` under the request `id`. Its input hash
/// may differ from the listed one, because `staging` can move between the landing and the run.
fn newest_run(conn: &Connection, id: &str, check: &RequestedCheck) -> Result<Option<Run>> {
    let row = conn
        .query_row(
            "SELECT r.outcome, r.machine, r.hash, b.commit_sha
             FROM results r JOIN records b ON b.id = r.record AND b.machine = r.machine
             WHERE r.check_name = ?1 AND r.platform = ?2 AND b.ticket = ?3 AND b.verb = 'test'
               AND b.family = ?4 AND b.commit_sha IS NOT NULL AND r.machine NOT GLOB 'cloud-*'
             ORDER BY r.at DESC, r.record DESC LIMIT 1",
            params![
                check.key.check.as_str(),
                check.key.platform.map_or("", Os::as_str),
                id,
                check.key.check.family(),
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
        failed: outcome == "fail",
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
        let Some(run) = newest_run(conn, id, check)?.filter(|run| run.failed) else {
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

/// Moves the unclaimed request `id` to `tip`, or closes it when its landing's ticket has closed.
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
    let landing = &request.landing;
    if tickets::load(conn, landing)?.is_none_or(|landing| landing.status == Status::Closed) {
        let close = Operation::Close {
            id: id.to_owned(),
            reason: format!(
                "{landing}, whose cloud landing waited for this request, closed before a worker \
                 claimed it."
            ),
            include_ready: false,
        };
        if clearing::apply(conn, &ticket, vec![close], now)? {
            report.tickets_closed.push(id.to_owned());
        }
        return Ok(());
    }
    // A landing may have reported at a newer tip than the one this pass fetched.
    if !on_staging(&repo.repo, tip, &request.baseline)? && request.move_to(tip) {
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
