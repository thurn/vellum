//! The tier test on `POST /batch`: a session that is working a ticket is refused when it files
//! another with no `tier:` label, on the new ticket or on an ancestor.
//!
//! On 2026-12-24 a worker filed a ticket that changes the game's rules kernel without a label.
//! Dispatch ran it on the `light` model, which is what an unlabeled ticket gets, and the comment
//! asking for a stronger one reached nobody. A person's ticket and one that a program files
//! (`--automatic`) are not judged.

use rusqlite::{Connection, OptionalExtension as _};

use ignite_core::protocol::tickets::{BatchReply, BatchRequest, Operation, TicketType};
use ignite_store::Result;
use ignite_store::hub::pins;

/// The refusal of the applied `batch`, or `None` when `actor` is no worker or every ticket it
/// created has a tier. A worker is a session that holds a ticket, or a cloud session (`cloud`),
/// which files tickets only while it holds its own and for some minutes after it landed it. An epic needs none, since each of its children has its own.
pub(super) fn check(
    conn: &Connection,
    batch: &BatchRequest,
    reply: &BatchReply,
    actor: &str,
    cloud: bool,
) -> Result<Option<String>> {
    let mut untiered = Vec::new();
    for (operation, result) in batch.ops.iter().zip(&reply.results) {
        if let Operation::Create { fields, .. } = operation
            && fields.ticket_type != Some(TicketType::Epic)
            && pins::model_labels(conn, result.id.as_str())?.tier.is_none()
        {
            untiered.push(fields.title.clone().unwrap_or_default());
        }
    }
    if untiered.is_empty() || !(cloud || holds_a_ticket(conn, actor)?) {
        return Ok(None);
    }
    Ok(Some(format!(
        "No tier label on: {}. Dispatch would run it on the cheapest model. Add a `tier:` label, \
         such as `--labels tier:high` for design work or `--labels tier:light` for mechanical \
         work.",
        untiered.join("; ")
    )))
}

fn holds_a_ticket(conn: &Connection, actor: &str) -> Result<bool> {
    let held = conn
        .query_row(
            "SELECT 1 FROM tickets WHERE assignee = ?1 AND status = 'in_progress' LIMIT 1",
            [actor],
            |_| Ok(()),
        )
        .optional()?;
    Ok(held.is_some())
}
