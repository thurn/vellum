//! The parts of its verdicts a canonical verifier posts while a train round runs (see
//! [`ignite_core::tipround::shared::train::partial`]).
//!
//! A part appends to the platform's stored evidence, so a pass it carries counts as a verdict
//! gain at once: the train's progress, its estimated finish and the stall detector in upkeep all
//! see it before the round ends. Every post, a part without keys included, also records when the
//! platform last posted, which upkeep reads as the round being alive. A failure it carries
//! starts the repair window when the policy allows a repair now, as a round's final evidence
//! does, and upkeep files the repair ticket from it (see `settled`).

use std::collections::HashSet;

use ignite_core::config::Os;
use ignite_core::ids::InputHash;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::partial::{PART_KEYS, Part};
use ignite_core::tipround::shared::train::{Evidence, Lease, Operation, Phase, Pin};
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::progress::{store, stored};
use super::{authorize, reject, sql_id};
use crate::Result;

/// Appends `part` to `platform`'s evidence for the lease's generation and records the post.
/// `policy` is the hash of the policy the train verifies under now.
pub fn save(
    tx: &Transaction<'_>,
    lease: &Lease,
    platform: Os,
    part: &Part,
    policy: &InputHash,
    now: Timestamp,
) -> Result<()> {
    let (mut train, operation) = authorize(tx, lease, now)?;
    if train.phase != Phase::Verifying || operation != Operation::Verify(platform) {
        return Err(reject(
            "only a current verifier can post its train verdicts",
        ));
    }
    if part.policy_hash != *policy {
        return Err(reject("the posted verdicts are for another train policy"));
    }
    if part.required.len() + part.passed.len() + part.failed.len() > PART_KEYS {
        return Err(reject("a part of the train verdicts is too large"));
    }
    let pin = &train.pin;
    tx.execute(
        "INSERT INTO train_partial_posts(train,generation,platform,at) VALUES(?1,?2,?3,?4)
         ON CONFLICT(train,generation,platform) DO UPDATE SET at=excluded.at
         WHERE excluded.at > train_partial_posts.at",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            platform.as_str(),
            now.to_string()
        ],
    )?;
    if part.is_empty() {
        return Ok(());
    }
    let mut evidence = stored(tx, pin, platform)?.unwrap_or_else(|| Evidence {
        pin: pin.clone(),
        platform,
        policy_hash: part.policy_hash.clone(),
        listing_complete: false,
        required: Vec::new(),
        passed: Vec::new(),
        failed: Vec::new(),
        dropped_witnesses: Vec::new(),
        deferred: Vec::new(),
        incomplete: Vec::new(),
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
    });
    if evidence.policy_hash != part.policy_hash {
        return Err(reject("the posted verdicts are for another train policy"));
    }
    let previous = evidence.passed.len() + evidence.failed.len();
    let mut required: HashSet<_> = evidence.required.iter().cloned().collect();
    for key in &part.required {
        if required.insert(key.clone()) {
            evidence.required.push(key.clone());
        }
    }
    // `deferred` is disjoint from `required`: a key the round now requires is no longer deferred.
    evidence.deferred.retain(|key| !required.contains(key));
    let failed: HashSet<_> = evidence.failed.iter().collect();
    let mut passed: HashSet<_> = evidence.passed.iter().cloned().collect();
    let mut added = Vec::new();
    for key in &part.passed {
        if !required.contains(key) || failed.contains(key) {
            return Err(reject(
                "a posted train pass is not an obligation or has failed",
            ));
        }
        if passed.insert(key.clone()) {
            added.push(key.clone());
        }
    }
    evidence.passed.extend(added);
    let mut failed: HashSet<_> = failed.into_iter().cloned().collect();
    let mut added = Vec::new();
    for key in &part.failed {
        if !required.contains(key) || passed.contains(key) {
            return Err(reject(
                "a posted train failure is not an obligation or has passed",
            ));
        }
        if failed.insert(key.clone()) {
            added.push(key.clone());
        }
    }
    let new_failure = !added.is_empty();
    evidence.failed.extend(added);
    evidence
        .incomplete
        .retain(|key| !passed.contains(key) && !failed.contains(key));
    store(tx, &evidence, previous, now)?;
    if new_failure {
        super::settled::start_window(tx, &mut train, now)?;
    }
    Ok(())
}

/// When `platform` last posted a part during the generation of `pin`.
pub(super) fn posted_at(conn: &Connection, pin: &Pin, platform: Os) -> Result<Option<Timestamp>> {
    conn.query_row(
        "SELECT at FROM train_partial_posts WHERE train=?1 AND generation=?2 AND platform=?3",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            platform.as_str()
        ],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|at| super::parse("last train post", &at))
    .transpose()
}

#[cfg(test)]
#[path = "partial_tests.rs"]
mod tests;
