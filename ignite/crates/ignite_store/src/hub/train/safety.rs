//! Track the original receipt until verified delivery or owned deferral. The
//! promotion and reconciliation observations advance the receipt in the same
//! transactions as the train, so a restart cannot reset its age.

use std::collections::BTreeSet;

use ignite_core::ids::Commit;
use ignite_core::protocol::tickets::Status;
use ignite_core::time::Timestamp;
use ignite_core::tipround::AcceptedLanding;
use ignite_core::tipround::shared::train::{BranchDecision, BranchDisposition};
use rusqlite::{Connection, Transaction, params};
use serde::{Deserialize, Serialize};

use super::{Shipment, groups, json, parse, sql_id};
use crate::Result;
use crate::hub::{meta, tickets};

const COHORT: &str = "train_frozen_receipts";

#[derive(Serialize, Deserialize)]
struct Cohort {
    since: Timestamp,
    receipts: BTreeSet<Commit>,
}

pub fn freeze(tx: &Transaction<'_>, since: Timestamp) -> Result<()> {
    let mut query =
        tx.prepare_cached("SELECT commit_sha FROM candidate_receipts WHERE train_pending > 0")?;
    let mut rows = query.query([])?;
    let mut receipts = BTreeSet::new();
    while let Some(row) = rows.next()? {
        receipts.insert(parse("landing receipt", &row.get::<_, String>(0)?)?);
    }
    meta::put(tx, COHORT, &Cohort { since, receipts })
}

pub fn caught_up(conn: &Connection, since: Timestamp) -> Result<bool> {
    let Some(cohort) = meta::get::<Cohort>(conn, COHORT)?.filter(|c| c.since == since) else {
        // A freeze declared before train activation has only a receipt cutoff.
        return Ok(oldest(conn, true)?.is_none_or(|r| r.accepted_at > since));
    };
    Ok(!conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM candidate_receipts WHERE train_pending > 0
         AND commit_sha IN (SELECT value FROM json_each(?1)))",
        [json(&cohort.receipts)?],
        |row| row.get::<_, bool>(0),
    )?)
}

pub(crate) fn urgent(
    conn: &Connection,
    since: Timestamp,
    waiting: &[AcceptedLanding],
) -> Result<bool> {
    let cohort = meta::get::<Cohort>(conn, COHORT)?.filter(|c| c.since == since);
    Ok(waiting.iter().any(|r| match &cohort {
        Some(cohort) => cohort.receipts.contains(&r.commit),
        None => r.accepted_at <= since,
    }))
}

// NULL is a receipt whose presence in staging has not been established in train
// mode. A receipt is at 1 while it waits for release, at 2 while it waits for
// reconciliation, and stays at 0 once reconciled.
pub(crate) fn track<'a>(
    tx: &Transaction<'_>,
    receipts: impl Iterator<Item = &'a Commit>,
) -> Result<()> {
    tx.execute(
        "UPDATE candidate_receipts SET train_pending=1
         WHERE train_pending IS NULL AND accepted_at IS NOT NULL
           AND commit_sha IN (SELECT value FROM json_each(?1))",
        [json(&receipts.collect::<Vec<_>>())?],
    )?;
    Ok(())
}

/// A new freeze uses unshipped receipts. A freeze already in force also waits
/// for the reconciliation of the receipts its promotion accounted for.
pub fn oldest(conn: &Connection, include_reconciling: bool) -> Result<Option<AcceptedLanding>> {
    let mut query = conn.prepare_cached(
        "SELECT commit_sha,accepted_at FROM candidate_receipts
         WHERE train_pending > 0 AND train_pending <= ?1",
    )?;
    let mut rows = query.query([if include_reconciling { 2 } else { 1 }])?;
    let mut oldest: Option<AcceptedLanding> = None;
    while let Some(row) = rows.next()? {
        let commit = parse("landing receipt", &row.get::<_, String>(0)?)?;
        let accepted_at = parse("landing acceptance", &row.get::<_, String>(1)?)?;
        if oldest
            .as_ref()
            .is_none_or(|r| (accepted_at, &commit) < (r.accepted_at, &r.commit))
        {
            oldest = Some(AcceptedLanding {
                commit,
                accepted_at,
            });
        }
    }
    Ok(oldest)
}

pub(super) fn promoted(tx: &Transaction<'_>, shipment: &Shipment) -> Result<()> {
    let mut update = tx.prepare_cached(
        "UPDATE candidate_receipts SET train_pending=2 WHERE commit_sha=?1 AND train_pending=1",
    )?;
    for group in groups(tx, shipment.train)? {
        if shipment.decisions.iter().all(|entry| {
            entry.disposition.source != group.receipt
                || (!entry.excluded
                    && matches!(
                        entry.disposition.train,
                        BranchDisposition::Retained | BranchDisposition::IntentionalDifference(_)
                    ))
        }) {
            update.execute([group.receipt.as_str()])?;
        }
    }
    for entry in &shipment.decisions {
        let decision = &entry.disposition;
        let delivered = !entry.excluded
            && (decision.verified_replacement.is_some()
                || matches!(
                    decision.train,
                    BranchDisposition::Applied(_) | BranchDisposition::Equivalent(_)
                ));
        if delivered || (entry.excluded && confirmed_exclusion(tx, entry)?) {
            update.execute([decision.source.as_str()])?;
        }
    }
    Ok(())
}

fn confirmed_exclusion(tx: &Transaction<'_>, entry: &BranchDecision) -> Result<bool> {
    let decision = &entry.disposition;
    let BranchDisposition::Removed(removed) = &decision.train else {
        return Ok(false);
    };
    if !tickets::load(tx, decision.owner.as_str())?
        .is_some_and(|owner| owner.status != Status::Closed)
    {
        return Ok(false);
    }
    // The journal names the first receipt of an undo. The disposition names
    // this receipt and the generation in which the same undo removed it.
    Ok(tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM train_effects WHERE train=?1 AND generation=?2
         AND (json_type(operation, '$.exclude')='text' OR json_type(operation, '$.revert_train')='text')
         AND json_extract(effect_json, '$.finalized_at') IS NOT NULL
         AND json_extract(effect_json, '$.observed.remote')=?3
         AND json_extract(effect_json, '$.intent.target')=?3)",
        params![
            sql_id(decision.pin.train.0)?,
            sql_id(decision.pin.generation)?,
            removed.as_str(),
        ],
        |row| row.get(0),
    )?)
}

pub(super) fn reconciled(tx: &Transaction<'_>) -> Result<()> {
    // There is only one unreconciled promotion at a time.
    tx.execute(
        "UPDATE candidate_receipts SET train_pending=0 WHERE train_pending=2",
        [],
    )?;
    Ok(())
}
