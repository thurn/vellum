//! The verbs each machine reports running for a ticket, such as a `land` whose session has
//! stopped waiting on it. Upkeep keeps such a ticket's claim however long its session has run
//! no command of its own (see `ignite_hub`'s `stuck_held`).

use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::protocol::machine_state::TicketOperation;
use ignite_core::time::Timestamp;

use crate::Result;

/// Replaces the operations recorded for `machine` with the ones its heartbeat reports.
pub fn replace(conn: &Connection, machine: &str, operations: &[TicketOperation]) -> Result<()> {
    conn.execute(
        "DELETE FROM ticket_operations WHERE machine = ?1",
        [machine],
    )?;
    for operation in operations {
        conn.execute(
            "INSERT OR IGNORE INTO ticket_operations (machine, ticket, verb, started)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                machine,
                operation.ticket.as_str(),
                operation.verb,
                operation.started.to_string(),
            ],
        )?;
    }
    Ok(())
}

/// The verb running on `machine` for `ticket` that started first, if the machine's last
/// heartbeat reported one and arrived at or after `seen_since`. A machine that has stopped
/// sending heartbeats is not taken at its word: its last report may be long out of date.
pub fn running(
    conn: &Connection,
    machine: &str,
    ticket: &str,
    seen_since: Timestamp,
) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT o.verb FROM ticket_operations o JOIN machines m ON m.id = o.machine
             WHERE o.machine = ?1 AND o.ticket = ?2 AND m.last_seen >= ?3
             ORDER BY o.started LIMIT 1",
            params![machine, ticket, seen_since.to_string()],
            |row| row.get(0),
        )
        .optional()?)
}
