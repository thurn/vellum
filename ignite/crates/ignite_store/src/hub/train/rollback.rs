//! A disabled train retains publication authority until an authenticated
//! verifier has accounted for every push and every train-only change.

use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{BranchDisposition, Operation, Phase, Record, Rollback};
use rusqlite::{Transaction, params};

use super::{dispositions, exclusions, history, json, sql_id, transition, unfinished};
use crate::Result;

pub(crate) fn mark(tx: &Transaction<'_>, state: &Rollback) -> Result<()> {
    tx.execute(
        "UPDATE train_records SET rollback_json=?1 WHERE id=(SELECT max(id) FROM train_records)",
        [json(state)?],
    )?;
    Ok(())
}

/// An exclusion survives a cut and belongs to the original receipt. Even
/// after a staging undo its owner can land a replacement that legacy rounds
/// cannot test against the original failure. A repair that `master` has and `staging` still lacks
/// blocks it as well, because a legacy round would ship `staging` without the repair.
pub(crate) fn excluded(tx: &Transaction<'_>) -> Result<bool> {
    if let Some((ticket, source)) = super::owed::missing(tx)? {
        mark(
            tx,
            &Rollback::Blocked(format!(
                "Land adaptation {ticket} of shipped repair {source} on staging before disabling trains."
            )),
        )?;
        return Ok(true);
    }
    let Some(d) = exclusions(tx)?.into_iter().next() else {
        return Ok(false);
    };
    mark(
        tx,
        &Rollback::Blocked(format!(
            "Re-enable trains to verify the replacement for deferred landing {} with repair owner {} before disabling trains.",
            d.source, d.owner
        )),
    )?;
    Ok(true)
}

/// Poll is sent only after Git proves that staging descends from master.
/// Diverged can recover a shipment but can never retire an unshipped cut.
pub(crate) fn poll(
    tx: &Transaction<'_>,
    record: &Record,
    master: &Commit,
    staging: &Commit,
    history: &[Commit],
    now: Timestamp,
) -> Result<()> {
    let pin = &record.pin;
    let block = |reason| mark(tx, &Rollback::Blocked(reason));
    if let Some(effect) = unfinished(tx, pin.train)? {
        return block(format!(
            "Check the remote for the recorded {:?} target {} on train {} and let a canonical verifier report it. Do not repeat the push.",
            effect.intent.operation, effect.intent.target, pin.train.0
        ));
    }
    if record.phase == Phase::Reconciling {
        return mark(tx, &Rollback::Draining);
    }
    if master != &record.expected_master
        || history.last() != Some(staging)
        || !history.contains(&record.cut)
        || history.contains(master)
    {
        return block(format!(
            "Refresh staging and confirm that it contains cut {} above the expected master {}.",
            record.cut, record.expected_master
        ));
    }
    history::adaptations_ready(tx, record, history, now)?;
    for d in dispositions(tx, pin.train)? {
        match &d.staging {
            BranchDisposition::Applied(copy) | BranchDisposition::Equivalent(copy)
                if history.contains(copy) => {}
            BranchDisposition::Removed(_) | BranchDisposition::Retained
                if matches!(d.train, BranchDisposition::Removed(_)) => {}
            BranchDisposition::Adaptation(owner) => {
                return block(format!(
                    "Land adaptation {owner} for train repair {} on staging and confirm its receipt.",
                    d.source
                ));
            }
            _ => {
                return block(format!(
                    "Confirm staging delivery of {} for {} before retiring train {}. Re-enable trains if the repair needs further work.",
                    d.source, d.owner, pin.train.0
                ));
            }
        }
    }
    if excluded(tx)? {
        return Ok(());
    }
    // A journal gap cannot be explained by the absence of a disposition.
    match history::changes(tx, record, now) {
        Err(crate::StoreError::Rejected(reason)) => {
            return block(format!(
                "Recover the staging decisions for train {} at {} before retiring it. {reason}",
                pin.train.0, pin.head
            ));
        }
        Err(error) => return Err(error),
        Ok(_) => {}
    }
    let owner = tx.query_row(
        "SELECT min(r.ticket) FROM train_repairs r JOIN tickets t ON t.id=r.ticket
         WHERE r.train=?1 AND t.status!='closed'",
        params![sql_id(pin.train.0)?],
        |r| r.get::<_, Option<String>>(0),
    )?;
    if let Some(owner) = owner {
        return block(format!(
            "Re-enable train {} to finish repair {owner} before disabling trains.",
            pin.train.0
        ));
    }
    if record.phase == Phase::Repairing
        || super::evidence(tx, pin)?
            .iter()
            .any(|e| !e.failed.is_empty())
    {
        return block(format!(
            "Re-enable train {} to resolve the failure at {} before disabling trains.",
            pin.train.0, pin.head
        ));
    }
    // Completion releases the unique slot but creates no shipment or
    // reconciliation. Receipts still belong to the next legacy selection.
    let mut retired = record.clone();
    transition(tx, &mut retired, Phase::Complete, now)?;
    mark(tx, &Rollback::Draining)
}

pub(crate) fn recovery(op: &Operation) -> bool {
    matches!(op, Operation::Propagate(_) | Operation::RevertStaging(_))
}
