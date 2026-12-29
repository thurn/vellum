use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::protocol::tickets::{Status, Ticket, TicketWorker};

use crate::Result;

/// Returns the worker reporting work on this ticket for the current claim.
pub fn for_ticket(conn: &Connection, ticket: &Ticket) -> Result<Option<TicketWorker>> {
    let (Status::InProgress, Some(machine), Some(session)) =
        (ticket.status, &ticket.machine, &ticket.session)
    else {
        return Ok(None);
    };
    Ok(conn
        .query_row(
            "SELECT COALESCE(m.name, w.machine), w.state, w.command, w.command_since,
                    w.command_running, w.last_running_at
             FROM workers w LEFT JOIN machines m ON m.id = w.machine
             WHERE w.machine = ?1 AND w.session = ?2 AND w.ticket = ?3 AND w.role = 'worker'",
            params![machine.as_str(), session.as_str(), ticket.id.as_str()],
            |row| {
                Ok(TicketWorker {
                    machine: row.get(0)?,
                    state: row.get(1)?,
                    command: row.get(2)?,
                    command_since: row.get(3)?,
                    command_running: row.get(4)?,
                    last_running_at: row.get(5)?,
                })
            },
        )
        .optional()?)
}
