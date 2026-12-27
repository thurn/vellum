//! A published budget that makes trains verify more waits for the next cut (see
//! `ignite_core::tipround::shared::train::Budget`).
//!
//! Until then the hub stores and serves the new policy with the active train's budget in place
//! of its own, so the hub, upkeep and the verifiers all read one policy. The budget it holds
//! back is kept beside the policy, and the cut of the next train applies it.

use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::Budget;
use rusqlite::{Connection, Transaction};

use crate::Result;
use crate::hub::{candidate_round, meta};

const KEY: &str = "train_held_budget";

/// The policy to put in force when `published` is: `published` itself, or `published` with the
/// active train's budget when its own would make that train verify more.
pub(crate) fn admit(tx: &Transaction<'_>, published: &Policy) -> Result<Policy> {
    let status = super::status(tx)?;
    let current = candidate_round::policy(tx)?.and_then(|policy| policy.budget());
    if status.rollback.is_none()
        && let Some(record) = status.active
        && let (Some(current), Some(next)) = (current, published.budget())
        && next.verifies_more_than(current)
    {
        if meta::get::<Budget>(tx, KEY)? != Some(next) {
            eprintln!(
                "ignite hub: train {} keeps verify_minutes = {} and deadline_minutes = {}; the \
                 published {} and {} apply from the next cut",
                record.pin.train.0,
                current.verify_minutes,
                current.deadline_minutes,
                next.verify_minutes,
                next.deadline_minutes,
            );
        }
        meta::put(tx, KEY, &next)?;
        return Ok(published.with_budget(current));
    }
    tx.execute("DELETE FROM meta WHERE key=?1", [KEY])?;
    Ok(published.clone())
}

/// Puts the budget held back during the last train in force in `policy`, because a new train is
/// being cut.
pub(crate) fn release(tx: &Transaction<'_>, policy: &mut Policy) -> Result<()> {
    if let Some(next) = meta::get::<Budget>(tx, KEY)? {
        *policy = policy.with_budget(next);
        candidate_round::put_policy(tx, policy)?;
        tx.execute("DELETE FROM meta WHERE key=?1", [KEY])?;
        super::policy_hash::reset(tx)?;
    }
    Ok(())
}

/// The budget in force while another is held back. A verifier reads its own budget from the
/// reviewed configuration, which already has the one held back.
pub(crate) fn in_force(conn: &Connection, policy: &Policy) -> Result<Option<Budget>> {
    Ok(meta::get::<Budget>(conn, KEY)?.and_then(|_| policy.budget()))
}
