//! Operating system routing for regression tickets.
//!
//! A regression ticket's `needs_os` follows the platforms of its current outstanding checks:
//! - Portable checks (`platform = ""` or `None`) require no operating system.
//! - When every platform-specific outstanding check shares one operating system, the ticket
//!   requires that operating system.
//! - When outstanding checks span more than one operating system (a mixed-platform group),
//!   `needs_os` is cleared so neither platform is excluded and the group is not stranded.
//! - An explicit `needs_os` set outside automatic regression routing is preserved.

use std::collections::BTreeSet;

use rusqlite::{Connection, params};
use serde_json::Value;

use ignite_core::config::Os;
use ignite_core::protocol::hub::RegressionReport;
use ignite_core::protocol::tickets::Ticket;
use ignite_store::Result;
use ignite_store::hub::{tickets, tips};

use crate::upkeep::filing;

/// The operating system `ticket` needs once `report` is active on it, combining any other
/// currently active checks on `ticket` with `report.platform`.
pub(super) fn needed_os(
    conn: &Connection,
    ticket: &Ticket,
    report: &RegressionReport,
) -> Result<Option<Os>> {
    if has_explicit_needs_os(conn, ticket)? {
        return Ok(ticket.needs_os);
    }
    let mut stmt = conn.prepare(
        "SELECT platform FROM regressions
         WHERE ticket = ?1 AND state IN (?2, ?3) AND check_name != ?4",
    )?;
    let rows = stmt.query_map(
        params![
            ticket.id.as_str(),
            tips::OPEN,
            tips::REOPENED,
            report.check.as_str(),
        ],
        |row| row.get::<_, Option<String>>(0),
    )?;
    let mut platforms = BTreeSet::new();
    for row in rows {
        if let Some(raw) = row?
            && let Some(os) = parse_os(&raw)
        {
            platforms.insert(os);
        }
    }
    if let Some(os) = report.platform {
        platforms.insert(os);
    }
    Ok((platforms.len() == 1).then(|| *platforms.iter().next().unwrap()))
}

fn parse_os(raw: &str) -> Option<Os> {
    [Os::Macos, Os::Windows, Os::Linux]
        .into_iter()
        .find(|os| os.as_str() == raw)
}

/// Whether `ticket.needs_os` was set explicitly (outside automatic regression routing) and
/// must be preserved instead of replaced by the outstanding checks' platforms.
fn has_explicit_needs_os(conn: &Connection, ticket: &Ticket) -> Result<bool> {
    if ticket.needs_os.is_none() {
        return Ok(false);
    }
    let history = tickets::history(conn, ticket.id.as_str())?;
    let created_as_regression = history.first().is_some_and(|row| {
        row.change
            .get("labels")
            .and_then(|value| value.get(1))
            .and_then(Value::as_array)
            .is_some_and(|labels| {
                labels
                    .iter()
                    .any(|label| label.as_str() == Some("regression"))
            })
    });
    let Some(latest) = history
        .iter()
        .rev()
        .find(|row| row.change.get("needs_os").is_some())
    else {
        return Ok(!created_as_regression);
    };
    if history.first().is_some_and(|first| first.seq == latest.seq) {
        return Ok(!created_as_regression);
    }
    let filers = filing::strings(&ticket.metadata, filing::FILERS_KEY);
    let mut automatic: BTreeSet<&str> = BTreeSet::from([filing::UPKEEP.actor]);
    if created_as_regression {
        automatic.insert(ticket.created_by.as_str());
    }
    for filer in &filers {
        automatic.insert(filer.as_str());
    }
    Ok(!automatic.contains(latest.actor.as_str()))
}
