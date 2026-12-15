//! Only the outstanding platform-specific failures constrain dispatch. Verification still
//! needs the platform of each check, even when the group can go to more than one OS.

use rusqlite::{Connection, params};
use serde_json::{Value, json};

use ignite_core::config::Os;
use ignite_core::protocol::hub::RegressionReport;
use ignite_core::protocol::tickets::Ticket;
use ignite_store::Result;
use ignite_store::hub::{tickets, tips};

use super::CULPRIT_CHECK_KEY;

/// The last requirement Ignite chose. A different requirement is an explicit host override.
pub(super) const AUTO_OS: &str = "ignite_regression_os";

/// Before Ignite recorded its choice, only creating a regression set its OS automatically.
/// An existing requirement on a ticket that received a moved check belongs to that ticket.
fn explicit_os(conn: &Connection, ticket: &Ticket) -> Result<bool> {
    if ticket.needs_os.is_none() {
        return Ok(false);
    }
    if let Some(automatic) = ticket.metadata.get(AUTO_OS) {
        return Ok(*automatic != json!(ticket.needs_os));
    }
    let history = tickets::history(conn, ticket.id.as_str())?;
    let Some((first, later)) = history.split_first() else {
        return Ok(true);
    };
    let regression = first
        .change
        .get("labels")
        .and_then(|labels| labels.get(1))
        .and_then(Value::as_array)
        .is_some_and(|labels| labels.iter().any(|label| label == "regression"));
    Ok(!regression || later.iter().any(|row| row.change.get("needs_os").is_some()))
}

/// Include the incoming report in place of the previous failure of the same check.
pub(super) fn needed_os(
    conn: &Connection,
    ticket: &Ticket,
    report: &RegressionReport,
) -> Result<Option<Os>> {
    if explicit_os(conn, ticket)? {
        return Ok(ticket.needs_os);
    }
    // Older rows relied on the ticket's OS for proof (see resolution::passing). Preserve it
    // before changing the ticket. A portable check already has an empty string.
    if let Some(os) = ticket.needs_os {
        conn.execute(
            "UPDATE regressions SET platform = ?2 WHERE ticket = ?1 AND platform IS NULL
             AND state IN (?3, ?4) AND check_name != ?5",
            params![
                ticket.id.as_str(),
                os.as_str(),
                tips::OPEN,
                tips::REOPENED,
                report.check.as_str()
            ],
        )?;
    }
    let mut stmt = conn.prepare(
        "SELECT DISTINCT platform FROM regressions
         WHERE ticket = ?1 AND state IN (?2, ?3) AND check_name != ?4 AND platform != ''",
    )?;
    let rows = stmt.query_map(
        params![
            ticket.id.as_str(),
            tips::OPEN,
            tips::REOPENED,
            report.check.as_str()
        ],
        |row| row.get::<_, String>(0),
    )?;
    let mut needed = report.platform;
    for row in rows {
        let platform = row?;
        if needed.is_some_and(|os| os.as_str() != platform) {
            // A mixed group can be repaired on either platform.
            return Ok(None);
        }
        needed = [Os::Macos, Os::Windows, Os::Linux]
            .into_iter()
            .find(|os| os.as_str() == platform);
    }
    Ok(needed)
}

/// When the old culprit's check is already fixed or has moved, its transcript must not
/// prevent a later search for the newly failing check from selecting an eligible worker.
pub(super) fn stale_culprit(
    conn: &Connection,
    ticket: &Ticket,
    report: &RegressionReport,
) -> Result<bool> {
    let Some(check) = ticket
        .metadata
        .get(CULPRIT_CHECK_KEY)
        .and_then(Value::as_str)
    else {
        return Ok(false);
    };
    if check == report.check.as_str() {
        return Ok(false);
    }
    conn.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM regressions WHERE ticket = ?1 AND check_name = ?2
         AND state IN (?3, ?4))",
        params![ticket.id.as_str(), check, tips::OPEN, tips::REOPENED],
        |row| row.get(0),
    )
    .map_err(Into::into)
}
