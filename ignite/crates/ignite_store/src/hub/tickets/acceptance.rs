//! One frozen estimate per acceptance. Dispatch can reserve a ticket for a worker
//! or claim it directly. Both paths hold the hub's write lock.

use ignite_core::protocol::tickets::{Ticket, TicketFields};
use rusqlite::{Connection, params};
use serde_json::{Map, Value, json};

use crate::Result;

/// An ordinary epic contains independent acceptances. A split task or an explicitly
/// grouped parent shares one contract with its children. Moving a ticket later does
/// not change the contract recorded when the ticket was filed.
pub(crate) fn assign(
    id: &str,
    parent: Option<&Ticket>,
    fields: &TicketFields,
    changes: &mut Map<String, Value>,
) {
    if fields.ticket_type.unwrap_or_default().has_worker_share() {
        return;
    }
    let inherited = parent.and_then(|ticket| {
        ticket
            .acceptance_id
            .as_deref()
            .or_else(|| (!ticket.ticket_type.has_worker_share()).then_some(ticket.id.as_str()))
    });
    let name = fields.acceptance_id.as_deref().or(inherited).unwrap_or(id);
    changes.insert("acceptance_id".into(), json!(name));
}

/// The first dispatched member carries the original estimate. A new piece of
/// the same work can never add weight, including after a release or revert.
pub(crate) fn freeze(
    conn: &Connection,
    ticket: &Ticket,
    changes: &mut Map<String, Value>,
) -> Result<()> {
    if ticket.frozen_weight.is_some() || ticket.ticket_type.has_worker_share() {
        return Ok(());
    }
    let id = ticket
        .acceptance_id
        .as_deref()
        .unwrap_or(ticket.id.as_str());
    let weight: u32 = conn.query_row(
        "SELECT CASE WHEN frozen_weight IS NOT NULL THEN 0 ELSE coalesce(estimate_minutes,0) END
         FROM tickets WHERE acceptance_id = ?1 OR (id = ?1 AND acceptance_id IS NULL)
         ORDER BY (frozen_weight IS NOT NULL) DESC, (id = ?1) DESC, created_at, id LIMIT 1",
        [id],
        |row| row.get(0),
    )?;
    changes.insert("acceptance_id".into(), json!(id));
    changes.insert("frozen_weight".into(), json!(weight));
    Ok(())
}

/// A reservation precedes the worker's claim. Record the allocation before the
/// worker sees the ticket, even if the reservation later lapses.
pub(crate) fn reserve(conn: &Connection, id: &str) -> Result<()> {
    let Some(ticket) = super::load(conn, id)? else {
        return Ok(());
    };
    let mut changes = Map::new();
    freeze(conn, &ticket, &mut changes)?;
    if let Some(weight) = changes.get("frozen_weight") {
        conn.execute(
            "UPDATE tickets SET acceptance_id=?2, frozen_weight=?3 WHERE id=?1 AND frozen_weight IS NULL",
            params![id, changes["acceptance_id"].as_str(), weight.as_i64()],
        )?;
    }
    Ok(())
}
