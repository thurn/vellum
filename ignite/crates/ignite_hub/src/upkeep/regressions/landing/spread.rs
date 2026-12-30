//! What one search's answer does for other regressions, and what happens to a search that ends
//! without one.
//!
//! One landing often breaks checks that sit on several tickets, and each search takes many
//! builds of old commits. So when a search names one landing, every other open regression
//! without a culprit is asked to test that landing first: its check runs at the landing's parent
//! and at the landing. The daemon does this because only it can tell whether the landing lies in
//! a regression's range.

use rusqlite::{Connection, TransactionBehavior, params};

use ignite_core::config::Os;
use ignite_core::protocol::hub::{
    FoundBy, LandingRegression, RegressionAttribution, RegressionReport, Suspect,
};
use ignite_core::protocol::tickets::{EdgeKind, Operation};
use ignite_core::time::Timestamp;
use ignite_core::tipround::CulpritSearch;
use ignite_store::hub::{edges, tickets, tips};
use ignite_store::{Result, StoreError};

use super::super::apply;
use super::{Pending, Queued, WANTED, queue, read_pending, searcher, store};
use crate::upkeep::filing::{Author, UPKEEP};

/// Drops the queued search of `check`.
pub(super) fn clear(conn: &Connection, check: &str) -> Result<()> {
    conn.execute(
        "UPDATE regressions SET landing_attribution = NULL WHERE check_name = ?1",
        params![check],
    )?;
    Ok(())
}

/// Drops every search whose answer is no longer wanted, and says on its ticket that it ended
/// without one. A search dropped in silence left its ticket saying that one still ran.
pub(crate) fn abandon(conn: &mut Connection, now: Timestamp) -> Result<()> {
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let unwanted = tx
        .prepare(&format!(
            "SELECT r.check_name, r.ticket FROM regressions r JOIN tickets t ON t.id = r.ticket
             WHERE r.landing_attribution IS NOT NULL AND NOT ({WANTED})"
        ))?
        .query_map(params![tips::OPEN, tips::REOPENED, tips::FIXED], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<std::result::Result<Vec<(String, String)>, _>>()?;
    for (check, id) in unwanted {
        if let Some(ticket) = tickets::load(&tx, &id)? {
            let at = ticket.claimed_at.map_or(now, |claimed| now.max(claimed));
            let note = Operation::Comment {
                id,
                text: format!(
                    "The culprit search for {check} ended without an answer: the check passed \
                     again, or the ticket closed, before the search finished."
                ),
            };
            apply(&mut tx, UPKEEP, &check, vec![note], at)?;
        }
        clear(&tx, &check)?;
    }
    tx.commit()?;
    Ok(())
}

/// Links the ticket of a search that confirmed its suspect to the ticket whose search named it,
/// so that one worker fixes them together.
pub(super) fn link(
    tx: &mut rusqlite::Transaction<'_>,
    author: Author,
    pending: &Pending,
    result: &RegressionAttribution,
    now: Timestamp,
) -> Result<()> {
    let (Some(suspect), Some(other)) = (&pending.suspect, &pending.linked_to) else {
        return Ok(());
    };
    let id = result.ticket.as_str();
    if !names_landing(&result.report)
        || result.report.first_bad != suspect.commit
        || id == other
        || edges::kind(tx, id, other)?.is_some()
        || edges::kind(tx, other, id)?.is_some()
    {
        return Ok(());
    }
    let edge = Operation::DepAdd {
        id: id.to_owned(),
        on: other.clone(),
        kind: Some(EdgeKind::Related),
        external: false,
    };
    let claimed = tickets::load(tx, id)?.and_then(|ticket| ticket.claimed_at);
    let at = claimed.map_or(now, |claimed| now.max(claimed));
    apply(tx, author, result.report.check.as_str(), vec![edge], at)?;
    Ok(())
}

/// Whether the search blamed exactly one landing that a ticket made.
fn names_landing(report: &RegressionReport) -> bool {
    report.caused_by.is_some()
        && report.suspects.is_empty()
        && matches!(
            report.search,
            Some(CulpritSearch::OneCandidate | CulpritSearch::Bisected { .. })
        )
}

/// Asks every other open regression without a culprit to test the landing `result` names.
pub(super) fn spread(
    conn: &Connection,
    author: Author,
    result: &RegressionAttribution,
    now: Timestamp,
) -> Result<()> {
    if !names_landing(&result.report) {
        return Ok(());
    }
    let commit = &result.report.first_bad;
    let rows = conn
        .prepare(
            "SELECT r.check_name, r.ticket, r.landing_attribution, r.first_bad, r.last_good,
                    r.platform, r.failure_output
             FROM regressions r JOIN tickets t ON t.id = r.ticket
             WHERE t.status != 'closed' AND r.state IN (?1, ?2) AND r.culprit_ticket IS NULL
               AND r.check_name != ?3",
        )?
        .query_map(
            params![tips::OPEN, tips::REOPENED, result.report.check.as_str()],
            |row| {
                Ok([
                    row.get::<_, String>(0)?,
                    row.get(1)?,
                    row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    row.get(3)?,
                    row.get(4)?,
                    row.get::<_, Option<String>>(5)?.unwrap_or_default(),
                    row.get::<_, Option<String>>(6)?.unwrap_or_default(),
                ])
            },
        )?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let here = searcher::os_of(conn, author.machine)?;
    for [
        check,
        ticket,
        queued,
        first_bad,
        last_good,
        platform,
        output,
    ] in rows
    {
        let only = queued.is_empty();
        if only {
            let platform = [Os::Macos, Os::Linux, Os::Windows]
                .into_iter()
                .find(|os| os.as_str() == platform);
            // The finder cannot run a check that failed only on another system.
            if platform.is_some() && platform != here {
                continue;
            }
            let invalid =
                |error: ignite_core::traits::Error| StoreError::Invalid(error.to_string());
            let baseline = LandingRegression {
                report: RegressionReport {
                    check: check.parse().map_err(invalid)?,
                    first_bad: first_bad.parse().map_err(invalid)?,
                    last_good: last_good.parse().map_err(invalid)?,
                    caused_by: None,
                    output,
                    suspects: Vec::new(),
                    platform,
                    search: None,
                    found_by: FoundBy::TipVerification,
                    detected_at: None,
                },
                inputs: Vec::new(),
                input_hash: None,
            };
            let queued = Queued {
                baseline: &baseline,
                handed_off: false,
            };
            queue(conn, &ticket, author.machine, queued, now)?;
        }
        let text: String = conn.query_row(
            "SELECT landing_attribution FROM regressions WHERE check_name = ?1",
            params![check],
            |row| row.get(0),
        )?;
        let mut pending = read_pending(&text)?;
        // One suspect at a time: a search already testing one keeps it.
        if pending.suspect.is_none() {
            pending.suspect = Some(Suspect {
                commit: commit.clone(),
                only,
            });
            pending.linked_to = Some(result.ticket.as_str().to_owned());
            store(conn, &check, &ticket, &pending)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "spread_tests.rs"]
mod tests;
