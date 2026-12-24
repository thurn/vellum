//! Limits on the tickets Ignite files on its own ([`super::apply_automatic`] and
//! [`super::apply_automatic_in`]).
//!
//! On 2026-12-02 one upkeep pass filed 811 regression tickets, one for each switched-off check.
//! The step built its own creates and called `apply_automatic_in` once per check. It went around
//! the hub's grouping of regressions, which keeps at most [`OPEN_REGRESSION_TICKETS`] open and
//! adds further checks to them. That grouping lived only in the hub's regression filer, so any
//! other caller could skip it. The store now enforces both limits below on every automatic
//! create, whichever module asks for it:
//!
//! - A create labeled `regression` is refused while [`OPEN_REGRESSION_TICKETS`] tickets hold an
//!   open regression. The count is the one the hub's regression filer uses to decide between a
//!   new ticket and adding the check to an open one, so that filer never reaches this refusal.
//!   One more ticket, marked with [`OVERFLOW_KEY`], may be open beyond the limit. It takes the
//!   failures that share no cause with a ticket a worker already holds. A second is refused
//!   until the first is closed or its landing is under way, since a landing takes no new check.
//! - Any other new root ticket (ID letter `A`) is refused once [`ROOTS_PER_HOUR`] were created in
//!   the past hour. Incident and justiciar tickets have letters of their own and are exempt, so
//!   upkeep can still file the incident that reports the limit. Regression tickets are exempt
//!   because the first limit already bounds them, and a failing check must always get a ticket.
//!
//! A refusal is an error that names the limit. Upkeep logs a failed step and goes on with the
//! next one, and its filing-limit step reports a reached limit as an incident.

use rusqlite::{Connection, params};
use serde_json::Value;

use ignite_core::protocol::tickets::TicketFields;
use ignite_core::time::Timestamp;

use crate::Result;
use crate::hub::ticket_operations;

/// How many tickets may hold an open regression at once. Further failing checks are added to
/// those tickets.
pub const OPEN_REGRESSION_TICKETS: usize = 3;

/// The metadata key, set to `true`, of the one regression ticket that may be open beyond
/// [`OPEN_REGRESSION_TICKETS`].
pub const OVERFLOW_KEY: &str = "ignite_regression_overflow";

/// How many root tickets with the letter `A` Ignite may create in one rolling hour. The busiest
/// hour from 2026-11-17 to 2026-12-01 had 23, in a burst of related tickets. Most busy hours had
/// 12 or fewer.
pub const ROOTS_PER_HOUR: usize = 20;

/// The window [`ROOTS_PER_HOUR`] counts over.
pub const WINDOW_SECONDS: f64 = 3_600.0;

const REGRESSION_LABEL: &str = "regression";

/// Why an automatic create of a ticket with `fields` must be refused now, or `None`. `letter` is
/// the root ID letter the ticket would get, or `None` for a child ticket.
pub(super) fn refusal(
    conn: &Connection,
    fields: &TicketFields,
    letter: Option<char>,
    now: Timestamp,
) -> Result<Option<String>> {
    let regression = fields
        .labels
        .as_ref()
        .is_some_and(|labels| labels.iter().any(|label| label == REGRESSION_LABEL));
    let overflow = fields
        .metadata
        .as_ref()
        .is_some_and(|metadata| metadata.get(OVERFLOW_KEY) == Some(&Value::Bool(true)));
    if regression && overflow {
        return Ok(overflow_ticket(conn, now)?.map(|ticket| {
            format!(
                "Ignite may not file another regression ticket beyond the limit of \
                 {OPEN_REGRESSION_TICKETS}: {ticket} is already open. Add the check to it."
            )
        }));
    }
    if regression {
        let open = open_regression_tickets(conn)?;
        return Ok((open >= OPEN_REGRESSION_TICKETS).then(|| {
            format!(
                "Ignite may not file another regression ticket: {open} tickets already hold \
                 open regressions, and the limit is {OPEN_REGRESSION_TICKETS}. Add the check to \
                 one of them, as the hub's regression filer does."
            )
        }));
    }
    if letter != Some('A') {
        return Ok(None);
    }
    let recent = recent_roots(conn, now)?.len();
    Ok((recent >= ROOTS_PER_HOUR).then(|| {
        format!(
            "Ignite may not file another ticket on its own: it filed {recent} in the past hour, \
             and the limit is {ROOTS_PER_HOUR}. Group the findings onto fewer tickets."
        )
    }))
}

/// How many tickets that are not closed hold a regression row, without the one marked with
/// [`OVERFLOW_KEY`].
pub fn open_regression_tickets(conn: &Connection) -> Result<usize> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT r.ticket) FROM regressions r JOIN tickets t ON t.id = r.ticket
         WHERE t.status != 'closed'
           AND json_extract(t.metadata, '$.ignite_regression_overflow') IS NOT 1",
        [],
        |row| row.get(0),
    )?;
    Ok(usize::try_from(count).unwrap_or(usize::MAX))
}

/// The open regression ticket beyond the limit that can still take a failing check, if there is
/// one. A ticket whose landing is under way takes none, and neither does an epic, which no
/// worker can claim.
pub fn overflow_ticket(conn: &Connection, now: Timestamp) -> Result<Option<String>> {
    let mut select = conn.prepare_cached(
        "SELECT t.id FROM tickets t
         WHERE t.status != 'closed' AND t.type NOT IN ('epic', 'milestone')
           AND json_extract(t.metadata, '$.ignite_regression_overflow') = 1
           AND EXISTS (SELECT 1 FROM regressions WHERE ticket = t.id)
         ORDER BY t.id",
    )?;
    let ids = select
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    for id in ids {
        if !ticket_operations::landing(conn, &id, now)? {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// A root ticket Ignite filed on its own in the past [`WINDOW_SECONDS`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentRoot {
    pub id: String,
    pub created_by: String,
    pub title: String,
}

/// The root tickets with the letter `A` created in the [`WINDOW_SECONDS`] before `now`, oldest
/// first. Regression tickets are left out, as [`refusal`] leaves them out of its count.
pub fn recent_roots(conn: &Connection, now: Timestamp) -> Result<Vec<RecentRoot>> {
    let since = now.plus_seconds(-WINDOW_SECONDS).to_string();
    let mut select = conn.prepare_cached(
        "SELECT id, created_by, title FROM tickets
         WHERE id GLOB 'A*' AND instr(id, '.') = 0 AND created_at > ?1
           AND NOT EXISTS (SELECT 1 FROM json_each(tickets.labels) WHERE value = ?2)
         ORDER BY created_at, id",
    )?;
    let roots = select
        .query_map(params![since, REGRESSION_LABEL], |row| {
            Ok(RecentRoot {
                id: row.get(0)?,
                created_by: row.get(1)?,
                title: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(roots)
}
