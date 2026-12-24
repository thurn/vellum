//! Ending temporary allocations (`ignite ticket update --allocation <n> --until <end>`): the
//! earlier value comes back at the given time, or once the given ticket is claimed or closed.

use rusqlite::{Connection, TransactionBehavior, params};

use ignite_core::allocation::{TEMPORARY_KEY, Temporary, Until};
use ignite_core::protocol::tickets::{BatchRequest, Operation, TicketFields};
use ignite_core::time::Timestamp;
use ignite_store::hub::batch::{self, BatchOutcome};
use ignite_store::hub::tickets;
use ignite_store::{Result, StoreError};

use super::filing::UPKEEP;

/// Restores the allocation of every ticket whose temporary one has ended; returns their IDs.
pub fn restore(conn: &mut Connection, now: Timestamp) -> Result<Vec<String>> {
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let set: Vec<(String, String)> = tx
        .prepare(&format!(
            "SELECT id, json_extract(metadata, '$.{TEMPORARY_KEY}') FROM tickets
             WHERE json_type(metadata, '$.{TEMPORARY_KEY}') = 'object' ORDER BY id"
        ))?
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut ops = Vec::new();
    let mut restored = Vec::new();
    for (id, temporary) in set {
        let temporary: Temporary = serde_json::from_str(&temporary)
            .map_err(|error| StoreError::Invalid(format!("{id}'s {TEMPORARY_KEY}: {error}")))?;
        if !ended(&tx, &temporary, now)? {
            continue;
        }
        // Editing the allocation also removes the record of the temporary one.
        ops.push(Operation::Update {
            id: id.clone(),
            set: Some(TicketFields {
                allocation: Some(temporary.restore),
                ..TicketFields::default()
            }),
            add_labels: Vec::new(),
            remove_labels: Vec::new(),
            set_meta: std::collections::BTreeMap::default(),
            unset_meta: Vec::new(),
        });
        restored.push(id);
    }
    if restored.is_empty() {
        return Ok(restored);
    }
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops,
    };
    if let BatchOutcome::Conflict(conflict) =
        batch::apply_automatic_in(&mut tx, &request, UPKEEP.actor, UPKEEP.machine, now)?
    {
        return Err(StoreError::Invalid(format!(
            "restoring temporary allocations: {conflict:?}"
        )));
    }
    tx.commit()?;
    Ok(restored)
}

fn ended(conn: &Connection, temporary: &Temporary, now: Timestamp) -> Result<bool> {
    let ticket = match &temporary.until {
        Until::Time(at) => return Ok(*at <= now),
        Until::Ticket(ticket) => ticket,
    };
    // A ticket that is gone can never be claimed.
    let Some(id) = tickets::resolve(conn, ticket.as_str())? else {
        return Ok(true);
    };
    // Read from the history, because a claim between two passes may already be released.
    Ok(conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM history WHERE ticket = ?1 AND at >= ?2
                        AND json_extract(change, '$.status[1]') IN ('in_progress', 'closed'))
             OR EXISTS (SELECT 1 FROM tickets WHERE id = ?1
                        AND status IN ('in_progress', 'closed'))",
        params![id.as_str(), temporary.since.to_string()],
        |row| row.get(0),
    )?)
}
