//! A lost reply is indistinguishable from a lost push until a writer reads the ref.
//! Keep the original intent, even when another writer reports that observation.

use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Effect, EffectId, Lease, Mutation, Observation, Operation, Phase, Record, RemedyEntry, TrainId,
};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::Serialize;

use super::reporting::{Shipment, current_decisions};
use super::{authorize, decode, json, list, reject, sql_id, transition};
use crate::Result;

pub fn effect(conn: &Connection, id: &EffectId) -> Result<Option<Effect>> {
    conn.query_row(
        "SELECT effect_json FROM train_effects WHERE train=?1 AND generation=?2 AND operation=?3",
        params![
            sql_id(id.train.0)?,
            sql_id(id.generation)?,
            json(&id.operation)?
        ],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|s| decode(&s))
    .transpose()
}

pub fn unfinished(conn: &Connection, train: TrainId) -> Result<Option<Effect>> {
    conn.query_row(
        "SELECT effect_json FROM train_effects WHERE train=?1
         AND json_extract(effect_json, '$.finalized_at') IS NULL",
        [sql_id(train.0)?],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|s| decode(&s))
    .transpose()
}

/// Keep a remedy, or the result of a recheck, beside the Git effects, with the machine that asked and why.
pub(super) fn remedy(tx: &Transaction<'_>, entry: &RemedyEntry) -> Result<()> {
    tx.execute(
        "INSERT INTO train_remedies(train,generation,remedy_json) VALUES(?1,?2,?3)",
        params![
            sql_id(entry.pin.train.0)?,
            sql_id(entry.pin.generation)?,
            json(entry)?
        ],
    )?;
    Ok(())
}

/// A train's journal: its Git effects in the order they were intended, and the operator
/// remedies applied to it, oldest first.
pub fn entries(conn: &Connection, train: TrainId) -> Result<(Vec<Effect>, Vec<RemedyEntry>)> {
    let effects = list(
        conn,
        "SELECT effect_json FROM train_effects WHERE train=?1
         ORDER BY json_extract(effect_json, '$.intended_at'), generation, operation",
        [sql_id(train.0)?],
    )?;
    let remedies = list(
        conn,
        "SELECT remedy_json FROM train_remedies WHERE train=?1 ORDER BY seq",
        [sql_id(train.0)?],
    )?;
    Ok((effects, remedies))
}

#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Intent {
    /// Only this result, after commit, grants permission to push.
    New,
    /// Read the remote if the saved effect has no final observation.
    Existing,
}

fn validate(train: &Record, mutation: &Mutation) -> Result<()> {
    let old = mutation.expected_ref.as_ref();
    let head = &train.pin.head;
    let valid = match mutation.operation {
        Operation::Cut => train.phase == Phase::Preparing && mutation.target == train.cut,
        Operation::Exclude(_) => {
            train.phase == Phase::Verifying && old == Some(head) && mutation.target != *head
        }
        Operation::Repair(_) | Operation::RevertTrain(_) => {
            train.phase == Phase::Repairing && old == Some(head) && mutation.target != *head
        }
        Operation::Promote => {
            train.phase == Phase::Promoting
                && old == Some(&train.expected_master)
                && mutation.target == *head
        }
        Operation::Reconcile => train.phase == Phase::Reconciling && old.is_some(),
        Operation::Propagate(_) | Operation::RevertStaging(_) => old.is_some(),
        Operation::Verify(_) | Operation::Attribute(_) | Operation::Recheck(_) => false,
    };
    if !valid {
        return Err(reject(
            "the operation does not match the train phase or expected ref",
        ));
    }
    Ok(())
}

pub fn intent(tx: &Transaction<'_>, mutation: &Mutation, now: Timestamp) -> Result<Intent> {
    record_intent(tx, mutation, None, &[], now)
}

pub(super) fn record_intent(
    tx: &Transaction<'_>,
    mutation: &Mutation,
    repair: Option<Box<ignite_core::tipround::shared::train::Append>>,
    sources: &[Commit],
    now: Timestamp,
) -> Result<Intent> {
    let (train, operation) = authorize(tx, &mutation.lease, now)?;
    if operation != mutation.operation {
        return Err(reject("the lease is for a different operation"));
    }
    let id = mutation.id();
    if let Some(saved) = effect(tx, &id)? {
        if saved.intent.expected_ref != mutation.expected_ref
            || saved.intent.target != mutation.target
        {
            return Err(reject("the effect already has a different intent"));
        }
        return Ok(Intent::Existing);
    }
    validate(&train, mutation)?;
    let mut removed_groups = sources.to_vec();
    if matches!(operation, Operation::Exclude(_)) {
        let plan = super::restoration::plan(tx, id.train)?;
        if plan.pending_staging || plan.operation().as_ref() != Some(&operation) {
            return Err(reject("no matching exclusion for this cut"));
        }
        removed_groups = plan.undo.into_iter().map(|g| g.receipt).collect();
    }
    if unfinished(tx, id.train)?.is_some() {
        return Err(reject("another train operation needs a remote observation"));
    }
    let entry = Effect {
        removed_groups,
        races: Vec::new(),
        displaced_catches: Vec::new(),
        repair,
        intent: mutation.clone(),
        intended_at: now,
        observed: None,
        finalized_at: None,
    };
    tx.execute(
        "INSERT INTO train_effects(train,generation,operation,effect_json) VALUES(?1,?2,?3,?4)",
        params![
            sql_id(id.train.0)?,
            sql_id(id.generation)?,
            json(&operation)?,
            json(&entry)?
        ],
    )?;
    Ok(Intent::New)
}

#[derive(Debug, PartialEq, Eq)]
#[must_use]
pub enum Completion {
    /// Commit the observation, keeping the original intent open for inspection.
    Mismatch,
    /// Include any associated ledger or ticket writes in this transaction only.
    Finalized,
    AlreadyFinalized,
}

#[derive(Serialize)]
struct PromotedEffect<'a> {
    #[serde(flatten)]
    effect: &'a Effect,
    shipment: Shipment,
}

/// A replacement lease may finish the original intent. Only observing the exact
/// target advances the train, and advancing its head invalidates all old proofs.
pub fn observe(
    tx: &Transaction<'_>,
    lease: &Lease,
    id: &EffectId,
    remote: Option<&Commit>,
    now: Timestamp,
) -> Result<Completion> {
    let (mut train, operation) = authorize(tx, lease, now)?;
    if id.train != train.pin.train
        || id.generation != train.pin.generation
        || id.operation != operation
    {
        return Err(reject("the effect does not match the lease"));
    }
    let mut entry = effect(tx, id)?.ok_or_else(|| reject("no intent for this effect"))?;
    if entry.finalized_at.is_some() {
        return Ok(Completion::AlreadyFinalized);
    }
    entry.observed = Some(Observation {
        at: now,
        remote: remote.cloned(),
    });
    let matched = remote == Some(&entry.intent.target);
    if matched {
        entry.finalized_at = Some(now);
    }
    // Reconciliation can update branch decisions. Keep the decisions that
    // governed delivery with the promotion that actually reached master.
    let stored = if matched && operation == Operation::Promote {
        let shipment = Shipment {
            train: id.train,
            at: now,
            head: entry.intent.target.clone(),
            decisions: current_decisions(tx, id.train)?
                .into_iter()
                .filter(|d| d.excluded || d.disposition.pin.train == id.train)
                .collect(),
        };
        super::safety::promoted(tx, &shipment)?;
        json(&PromotedEffect {
            effect: &entry,
            shipment,
        })?
    } else {
        json(&entry)?
    };
    tx.execute(
        "UPDATE train_effects SET effect_json=?1 WHERE train=?2 AND generation=?3 AND operation=?4",
        params![
            stored,
            sql_id(id.train.0)?,
            sql_id(id.generation)?,
            json(&operation)?
        ],
    )?;
    if !matched {
        return Ok(Completion::Mismatch);
    }
    if matches!(
        operation,
        Operation::RevertTrain(_) | Operation::RevertStaging(_)
    ) {
        super::deferral::finish(tx, &train, &entry.intent)?;
    }
    if matches!(operation, Operation::Exclude(_)) {
        super::restoration::observed(tx, &train, &entry.intent)?;
    }
    match operation {
        Operation::Cut => transition(tx, &mut train, Phase::Verifying, now)?,
        Operation::Repair(_) | Operation::RevertTrain(_) | Operation::Exclude(_) => {
            let cause = format!(
                "{} moved the train's head to {}",
                operation_name(&operation),
                entry.intent.target
            );
            super::generations::advance(tx, &mut train, &cause, now)?;
            train.pin.head = entry.intent.target.clone();
            if !super::owed::applied(tx, &mut train, &entry)?
                && let Some(repair) = entry.repair.as_deref()
            {
                super::repairs::enqueue(tx, &train.pin, repair)?;
            }
            transition(tx, &mut train, Phase::Verifying, now)?;
        }
        Operation::Promote => {
            super::owed::shipped(tx, &train)?;
            transition(tx, &mut train, Phase::Reconciling, now)?;
        }
        Operation::Reconcile => {
            super::safety::reconciled(tx)?;
            transition(tx, &mut train, Phase::Complete, now)?;
        }
        Operation::Propagate(_) | Operation::RevertStaging(_) => {}
        Operation::Verify(_) | Operation::Attribute(_) | Operation::Recheck(_) => {
            return Err(reject(
                "verification, attribution and a recheck have no Git intent",
            ));
        }
    }
    Ok(Completion::Finalized)
}

/// How a generation that moved the head is named in its journal entry.
fn operation_name(operation: &Operation) -> &'static str {
    match operation {
        Operation::Repair(_) => "a repair",
        Operation::RevertTrain(_) => "a revert",
        Operation::Exclude(_) => "an exclusion",
        _ => "an operation",
    }
}
