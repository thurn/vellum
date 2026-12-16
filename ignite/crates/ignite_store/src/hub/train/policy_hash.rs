//! The policy hash that a train's evidence is listed under.
//!
//! A verifier's evidence carries the hash the hub handed out with its lease, and the hub accepts
//! and seals only evidence that carries the hash it hands out now. That hash is the published
//! policy's `Policy::train_hash`, except after a publication that `Policy::same_train_evidence`
//! allows without a new generation: the active train then keeps the hash it was listed under,
//! so its evidence and a round in progress stay valid.

use ignite_core::ids::InputHash;
use ignite_core::tipround::shared::Policy;
use rusqlite::Connection;

use crate::Result;
use crate::hub::meta;

const KEY: &str = "train_policy_hash";

/// The hash that evidence for the active train must carry under `policy`, the published policy.
pub(crate) fn current(conn: &Connection, policy: &Policy) -> Result<InputHash> {
    Ok(meta::get::<InputHash>(conn, KEY)?.unwrap_or_else(|| policy.train_hash()))
}

/// Publication replaced `prior` and kept the active train's generation.
pub(crate) fn keep(conn: &Connection, prior: &Policy) -> Result<()> {
    if meta::get::<InputHash>(conn, KEY)?.is_none() {
        meta::put(conn, KEY, &prior.train_hash())?;
    }
    Ok(())
}

/// Publication started a new generation, or no train is active: the published policy's own hash
/// applies again.
pub(crate) fn reset(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM meta WHERE key=?1", [KEY])?;
    Ok(())
}
