//! A hub write that reads first and applies later without losing to other writers.
//!
//! The reads run outside the write transaction, so the hub's write lock is held only to apply
//! them. The write carries a precondition that refuses it when what it read has changed. A busy
//! fleet writes all the time, so every such attempt can be refused, above all by
//! [`Precondition::Seq`], which any write to any ticket fails. The last attempt therefore reads
//! and applies inside one immediate transaction, which no other write can come between.
//!
//! [`Precondition::Seq`]: ignite_core::protocol::tickets::Precondition::Seq

use std::ops::ControlFlow;

use rusqlite::{Connection, Transaction, TransactionBehavior};

use ignite_store::Result;

/// How often the read and write are tried, the last time under the write lock.
pub(crate) const ATTEMPTS: usize = 8;

/// Runs `prepare` and then `apply` in an immediate transaction until `apply` returns a result,
/// which commits it. `prepare` breaks with a result when there is nothing to write, so no write
/// lock is taken. `apply` returns `None` when its precondition refused the write, which rolls
/// the transaction back. `None` means that the attempt under the write lock was refused too.
pub(crate) fn fenced<P, T>(
    conn: &mut Connection,
    mut prepare: impl FnMut(&Connection) -> Result<ControlFlow<T, P>>,
    mut apply: impl FnMut(&mut Transaction<'_>, P) -> Result<Option<T>>,
) -> Result<Option<T>> {
    for _ in 1..ATTEMPTS {
        let plan = match prepare(conn)? {
            ControlFlow::Break(done) => return Ok(Some(done)),
            ControlFlow::Continue(plan) => plan,
        };
        let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if let Some(done) = apply(&mut tx, plan)? {
            tx.commit()?;
            return Ok(Some(done));
        }
    }
    let mut tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let done = match prepare(&tx)? {
        ControlFlow::Break(done) => return Ok(Some(done)),
        ControlFlow::Continue(plan) => apply(&mut tx, plan)?,
    };
    if done.is_some() {
        tx.commit()?;
    }
    Ok(done)
}
