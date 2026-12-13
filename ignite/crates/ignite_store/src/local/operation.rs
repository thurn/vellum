//! The verbs of one ticket run in separate processes. Keep the UUID and the
//! failed checks in the existing local metadata table across daemon restarts.

use crate::{Result, StoreError};
use ignite_core::ids::{CheckName, SessionId, TicketId};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Operation {
    pub id: String,
    leased_at: Option<String>,
    pub failures: BTreeSet<CheckName>,
}

fn read(
    conn: &Connection,
    key: &str,
    ticket: &TicketId,
    session: &SessionId,
) -> Result<(Option<Operation>, Option<String>)> {
    let lease: Option<String> = conn
        .query_row(
            "SELECT leased_at FROM trees WHERE ticket = ?1 AND session = ?2 AND state = 'leased'",
            params![ticket.as_str(), session.as_str()],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    let text: Option<String> = conn
        .query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()?;
    let operation = text
        .map(|value| {
            serde_json::from_str::<Operation>(&value)
                .map_err(|e| StoreError::Invalid(e.to_string()))
        })
        .transpose()?;
    // A finished verb can write timing data just after releasing the ticket.
    // A subsequent lease of the same ticket starts a new chain.
    Ok((
        operation.filter(|op| lease.is_none() || op.leased_at == lease),
        lease,
    ))
}

/// A check that also failed on the unmodified staging branch did not catch
/// this change. Forget it even if an earlier local check observed a failure.
pub fn observe(
    conn: &mut Connection,
    ticket: &TicketId,
    session: &SessionId,
    new_id: impl FnOnce() -> Result<String>,
    failed: &[CheckName],
    baseline: &[CheckName],
) -> Result<Operation> {
    let key = format!("operation:{ticket}:{session}");
    if failed.is_empty()
        && baseline.is_empty()
        && let (Some(op), _) = read(conn, &key, ticket, session)?
    {
        return Ok(op);
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (prior, leased_at) = read(&tx, &key, ticket, session)?;
    let mut op = match prior {
        Some(existing) => existing,
        None => Operation {
            id: new_id()?,
            leased_at,
            failures: BTreeSet::new(),
        },
    };
    op.failures.extend(failed.iter().cloned());
    for name in baseline {
        op.failures.remove(name);
    }
    let value = serde_json::to_string(&op).map_err(|e| StoreError::Invalid(e.to_string()))?;
    tx.execute(
        "INSERT INTO meta (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    tx.commit()?;
    Ok(op)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_and_reclaim_start_a_new_operation_even_in_the_same_session() {
        let mut conn = crate::local::open_in_memory().unwrap();
        let ticket = TicketId::new("tk.1").unwrap();
        let session = SessionId::new("worker").unwrap();
        let failure = CheckName::new("unit:a").unwrap();
        conn.execute(
            "INSERT INTO trees (id, path, kind, state, ticket, session, leased_at)
             VALUES ('tree-01','tree-01','ticket','leased','tk.1','worker','first')",
            [],
        )
        .unwrap();
        let prior = observe(
            &mut conn,
            &ticket,
            &session,
            || Ok("old".into()),
            &[failure],
            &[],
        )
        .unwrap();
        crate::local::trees::release(&conn, "tree-01", None, "ended").unwrap();
        assert_eq!(
            observe(&mut conn, &ticket, &session, || panic!(), &[], &[]).unwrap(),
            prior
        );
        assert!(
            crate::local::trees::lease(
                &conn,
                "tree-01",
                crate::local::trees::State::Leased,
                Some("tk.1"),
                Some("worker"),
                None,
                "second"
            )
            .unwrap()
        );
        let current = observe(&mut conn, &ticket, &session, || Ok("new".into()), &[], &[]).unwrap();
        assert_eq!(current.id, "new");
        assert!(current.failures.is_empty());
    }
}
