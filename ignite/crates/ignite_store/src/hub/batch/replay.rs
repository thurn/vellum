//! A batch file sent again. An agent repeats `ignite ticket batch` when the first answer was
//! slow, cut off or unclear, and applying it twice would file every ticket twice.

use rusqlite::Connection;

use ignite_core::ids::{Seq, TicketId};
use ignite_core::protocol::tickets::{
    BATCH_KEY_PREFIX, BatchReply, BatchRequest, Operation, OperationResult,
};
use ignite_core::time::Timestamp;

use super::create::{created_for, stored_key};
use crate::{Result, StoreError};

/// The reply to `batch` when it was applied within the last day, or `None` when it must be
/// applied. It was applied before when it creates a ticket and every create has a derived key
/// ([`BATCH_KEY_PREFIX`]) that an earlier create used. The caller then changes nothing: not the
/// creates, nor the comments, updates and preconditions beside them.
///
/// The reply has one result per operation, as the first reply did, and lists the created
/// tickets beside it.
pub fn replay_in(
    conn: &Connection,
    batch: &BatchRequest,
    now: Timestamp,
) -> Result<Option<(BatchReply, Vec<TicketId>)>> {
    let mut created = Vec::new();
    for (index, operation) in batch.ops.iter().enumerate() {
        let Operation::Create { request_key, .. } = operation else {
            continue;
        };
        let Some(key) = request_key
            .as_deref()
            .filter(|key| key.starts_with(BATCH_KEY_PREFIX))
        else {
            return Ok(None);
        };
        let Some(id) = created_for(conn, &stored_key(key), now)? else {
            return Ok(None);
        };
        created.push((index, parse(&id)?));
    }
    if created.is_empty() {
        return Ok(None);
    }
    let results = batch
        .ops
        .iter()
        .enumerate()
        .map(|(index, operation)| {
            let name = match operation {
                Operation::Create { .. } => format!("${index}"),
                Operation::Update { id, .. }
                | Operation::Claim { id }
                | Operation::Close { id, .. }
                | Operation::Reopen { id }
                | Operation::Defer { id, .. }
                | Operation::Comment { id, .. }
                | Operation::DepAdd { id, .. }
                | Operation::DepRemove { id, .. } => id.clone(),
            };
            let made = name.strip_prefix('$').and_then(|at| {
                let at: usize = at.parse().ok()?;
                created.iter().find(|(index, _)| *index == at)
            });
            Ok(OperationResult {
                id: match made {
                    Some((_, id)) => id.clone(),
                    None => parse(&name)?,
                },
                closed: Vec::new(),
                filed: Vec::new(),
                ready: None,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let seq: i64 = conn.query_row(
        "SELECT CAST(value AS INTEGER) FROM meta WHERE key = 'seq'",
        [],
        |row| row.get(0),
    )?;
    let reply = BatchReply {
        seq: Seq(seq.unsigned_abs()),
        results,
    };
    Ok(Some((
        reply,
        created.into_iter().map(|(_, id)| id).collect(),
    )))
}

fn parse(id: &str) -> Result<TicketId> {
    id.parse()
        .map_err(|e| StoreError::Invalid(format!("ticket ID: {e}")))
}
