//! Operator remedies for a train that cannot make progress by itself. They replace hand edits
//! to the hub's database: release train 1 was unblocked by deleting a platform's evidence row
//! over SSH, which left no record and lost the platform's verdicts until it reported again.
//! Each remedy checks the train's current pin and leaves a journal entry naming the machine
//! that asked for it and the reason.

use std::collections::HashSet;

use ignite_core::config::Os;
use ignite_core::ids::MachineId;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{
    Evidence, Operation, Phase, Pin, Record, Remedy, RemedyEntry, Response,
};
use rusqlite::{Connection, Transaction, params};

use super::{current, journal, json, latest, progress, reject, sql_id, transition};
use crate::Result;

/// Apply `remedy` to the train at `pin` and return the train as it now stands.
///
/// Only a staging adaptation can be nominated during reconciliation or repair. No remedy
/// can interrupt a Git operation waiting for an observation.
pub fn apply(
    tx: &Transaction<'_>,
    pin: &Pin,
    remedy: Remedy,
    machine: &MachineId,
    reason: &str,
    now: Timestamp,
) -> Result<Record> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(reject("a train remedy needs a reason"));
    }
    let mut train = current(tx, pin)?;
    let adaptation = match &remedy {
        Remedy::Nominate { source, owner, .. } => {
            train.phase == Phase::Reconciling || super::adaptation::owns(tx, source, owner)?
        }
        Remedy::Relist(_) | Remedy::Recut => false,
        // A request cannot vouch for checks. Only `recheck` writes this entry.
        Remedy::Rechecked { .. } => {
            return Err(reject("only the train's verifiers can report a recheck"));
        }
    };
    if train.phase != Phase::Verifying
        && !(adaptation && matches!(train.phase, Phase::Reconciling | Phase::Repairing))
    {
        return Err(reject(
            "this remedy applies only while the train is verifying",
        ));
    }
    if journal::unfinished(tx, train.pin.train)?.is_some() {
        return Err(reject("another train operation needs a remote observation"));
    }
    let mut covered = Vec::new();
    match &remedy {
        Remedy::Relist(platform) => relist(tx, pin, *platform, now)?,
        Remedy::Nominate {
            source,
            receipt,
            owner,
        } => {
            if adaptation {
                super::adaptation::nominate(tx, source, receipt, owner)?;
            } else {
                covered = super::nomination::nominate(tx, &mut train, source, receipt, owner)?;
            }
        }
        Remedy::Rechecked { .. } => unreachable!("refused above"),
        Remedy::Recut => {
            // A new generation invalidates every lease and starts every platform's evidence
            // empty. The head, the cut and the repair window stay as they were.
            let cause = format!("{machine} recut the train: {reason}");
            super::generations::advance(tx, &mut train, &cause, now)?;
            transition(tx, &mut train, Phase::Verifying, now)?;
        }
    }
    let remedy_named = remedy.clone();
    journal::remedy(
        tx,
        &RemedyEntry {
            remedy,
            pin: pin.clone(),
            machine: machine.clone(),
            reason: reason.to_owned(),
            at: now,
        },
    )?;
    if let Remedy::Nominate {
        source, receipt, ..
    } = &remedy_named
    {
        for (landing, owner) in covered {
            journal::remedy(
                tx,
                &RemedyEntry {
                    remedy: Remedy::Nominate {
                        source: landing,
                        receipt: receipt.clone(),
                        owner,
                    },
                    pin: pin.clone(),
                    machine: machine.clone(),
                    reason: format!("Undone with {source} for the same failure: {reason}"),
                    at: now,
                },
            )?;
        }
    }
    Ok(train)
}

/// Shrink the platform's obligations to the keys that have a verdict and mark its listing
/// incomplete. The verifier's next round reports its whole listing again, which replaces the
/// obligations, while every pass and failure recorded so far stays. The platform's verify lease
/// is revoked, so a round already running cannot report what it read before the relisting, and
/// any retry delay from a failed listing is cleared.
fn relist(tx: &Transaction<'_>, pin: &Pin, platform: Os, now: Timestamp) -> Result<()> {
    // A platform waiting out a failed listing's retry delay may verify again at once.
    super::clear_verification_block(tx, pin, platform)?;
    tx.execute(
        "DELETE FROM train_leases WHERE train=?1 AND generation=?2 AND operation=?3",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            json(&Operation::Verify(platform))?
        ],
    )?;
    let Some(old) = progress::stored(tx, pin, platform)? else {
        return Ok(());
    };
    let verdicts: HashSet<_> = old.passed.iter().chain(&old.failed).collect();
    let report = Evidence {
        listing_complete: false,
        failed_listings: Vec::new(),
        listing_failures: std::collections::BTreeMap::new(),
        required: old
            .required
            .iter()
            .filter(|key| verdicts.contains(key))
            .cloned()
            .collect(),
        ..old.clone()
    };
    progress::replace(tx, &old, &report, now)?;
    Ok(())
}

/// Fill `response` with what `ignite train show` prints: the report `ignite fleet` shows, every
/// platform's evidence counts for the latest train's pin, and that train's landings and journal. A helper
/// searches a verifying train's failures from the counts and the landings. While an exclusion
/// that conflicted holds the train, `exclusions` names every landing it still has to exclude, so
/// that a verifier can run the checks those landings do not affect.
pub fn show(
    conn: &Connection,
    policy: &Policy,
    now: Timestamp,
    response: &mut Response,
) -> Result<()> {
    response.status = super::status(conn)?;
    response.report = super::report(conn, Some(policy), now)?.map(Box::new);
    if let Some(record) = &response.status.active
        && let Some(conflict) = &record.exclusion_conflict
        && conflict.head == record.pin.head
    {
        response.exclusions = super::restoration::plan(conn, record.pin.train)?.undo;
    }
    if let Some(last) = latest(conn)? {
        response.groups = super::groups(conn, last.record.pin.train)?;
        response.evidence_counts = progress::evidence_counts(conn, &last.record.pin)?;
        (response.journal, response.remedies) = journal::entries(conn, last.record.pin.train)?;
        response.generations = super::generations::entries(conn, &last.record.pin)?;
        response.join_steps = super::join_steps::entries(conn, &last.record)?;
    }
    Ok(())
}
