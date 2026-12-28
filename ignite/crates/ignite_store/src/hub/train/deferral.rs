//! Keep the attribution and the full set of undone receipts across a lost
//! push reply. Only an observation changes Pending into Removed.
//!
//! Past the repair window, the search for culprits comes before any write to `staging`, a
//! repair's copy included, because the train cannot undo a landing until a search names it.

use ignite_core::config::Os;
use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    BranchDisposition::{self, Pending, Removed, Retained},
    Disposition, Lease, Mutation, Operation, Phase, Pin, Record, TrainId,
};
use rusqlite::{Connection, Transaction, params};

use super::{authorize, dispositions, failures, groups, json, reject, repairs, sql_id, unfinished};
use crate::Result;

pub(crate) fn broken(
    tx: &Transaction<'_>,
    lease: &Lease,
    build: &ResultKey,
    now: Timestamp,
) -> Result<()> {
    let (mut record, _) = authorize(tx, lease, now)?;
    record.broken_build = Some(build.clone());
    super::save(tx, &record)?;
    super::settled::start_window(tx, &mut record, now)?;
    super::set_phase(tx, lease, Phase::Repairing, now)
}

/// The host that saw the failure checks staging as well. A restarted host
/// first observes any intent for which it lost the result.
pub(crate) fn next(
    conn: &Connection,
    record: &Record,
    os: Os,
    now: Timestamp,
) -> Result<Option<Operation>> {
    let pin = &record.pin;
    if let Some(effect) = unfinished(conn, pin.train)? {
        return Ok(match effect.intent.operation {
            op @ (Operation::RevertTrain(_)
            | Operation::RevertStaging(_)
            | Operation::Propagate(_)
            | Operation::Exclude(_)) => Some(op),
            _ => None,
        });
    }
    let window_over = record.defer_at.is_some_and(|at| now >= at);
    if record.phase == Phase::Repairing
        && window_over
        && let Some(found) = search(conn, record, os, window_over)?
    {
        return Ok(Some(found));
    }
    if matches!(record.phase, Phase::Verifying | Phase::Repairing)
        && let Some(d) = super::propagation::next(conn, record)?
    {
        return Ok(Some(Operation::Propagate(d.source)));
    }
    if record.phase == Phase::Verifying {
        if let Some(revert) = staging_revert(conn, pin, os)? {
            return Ok(Some(revert));
        }
        let plan = super::restoration::plan(conn, pin.train)?;
        if !plan.pending_staging {
            // An exclusion that conflicted at this head conflicts again. Its owner's
            // ticket says how to resolve it.
            return Ok(plan.operation().filter(|op| {
                !matches!((op, &record.exclusion_conflict),
                    (Operation::Exclude(source), Some(c)) if c.holds(&pin.head, source))
            }));
        }
    }
    if record.phase == Phase::Repairing {
        if !window_over && let Some(found) = search(conn, record, os, window_over)? {
            return Ok(Some(found));
        }
        // The generation failed before this platform undid an earlier culprit on staging. The
        // search for the new culprits comes first, because the train waits for it.
        return staging_revert(conn, pin, os);
    }
    Ok(None)
}

/// The search for culprits that `os` still owes a repairing train, if any.
fn search(
    conn: &Connection,
    record: &Record,
    os: Os,
    window_over: bool,
) -> Result<Option<Operation>> {
    let pin = &record.pin;
    let attributed = attributed(conn, record)?;
    // The search ends with the window. Afterwards only a culprit on record gives the verifier
    // something to revert, unless no round has searched this generation at all.
    let searched = window_over && searched(conn, pin, os)?;
    let owed = failures(conn, pin)?
        .into_iter()
        .filter(|r| r.platform == os)
        .any(|report| {
            // An owed repair fixed these checks, so no landing of the cut broke them.
            report
                .failed
                .iter()
                .filter(|key| !record.owes_check(key))
                .any(|key| {
                    record.broken_build.as_ref() == Some(key)
                        || (window_over && !searched)
                        || attributed.contains(key) == window_over
                })
        });
    Ok(owed.then_some(Operation::Attribute(os)))
}

/// The revert on `staging` of a landing that the train already undid, while `staging` has no
/// decision about it. Only a platform on which the landing failed can confirm the failure there.
fn staging_revert(conn: &Connection, pin: &Pin, os: Os) -> Result<Option<Operation>> {
    for d in dispositions(conn, pin.train)? {
        if d.staging == Pending
            && matches!(d.train, Removed(_))
            && failures(conn, &d.pin)?
                .iter()
                .any(|e| e.platform == os && d.evidence.iter().any(|k| e.failed.contains(k)))
        {
            // A dependent receipt may sort before the original culprit.
            // The train intent names the source of the entire closure.
            let source = match repairs::owners(conn, pin.train)?
                .into_iter()
                .find(|(id, _)| *id == d.owner)
            {
                Some((_, r)) if r.blames(&d.source) => Some(d.source.clone()),
                Some((_, r)) => match r.cause {
                    repairs::Cause::Landing(source) => Some(source),
                    _ => reverted_source(conn, pin.train, &d.train)?,
                },
                None => None,
            }
            .ok_or_else(|| reject("the deferred group lost its owner"))?;
            return Ok(Some(Operation::RevertStaging(source)));
        }
    }
    Ok(None)
}

/// The culprit named by the train revert whose commit removed a landing, as `removed` records it.
fn reverted_source(
    conn: &Connection,
    train: TrainId,
    removed: &BranchDisposition,
) -> Result<Option<Commit>> {
    let (effects, _) = super::entries(conn, train)?;
    Ok(effects
        .into_iter()
        .find_map(|effect| match effect.intent.operation {
            Operation::RevertTrain(source) if *removed == Removed(effect.intent.target.clone()) => {
                Some(source)
            }
            _ => None,
        }))
}

/// The failures at the train's head that have a culprit on record.
pub(crate) fn attributed(conn: &Connection, record: &Record) -> Result<Vec<ResultKey>> {
    Ok(repairs::owners(conn, record.pin.train)?
        .into_iter()
        .flat_map(|(_, repair)| repair.evidence)
        .filter(|seen| seen.pin == record.pin && seen.attribution.is_some())
        .filter_map(|seen| seen.result)
        .collect())
}

/// Whether a round on `os` has claimed the search for the culprits of `pin`'s failures.
fn searched(conn: &Connection, pin: &Pin, os: Os) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM train_leases WHERE train=?1 AND generation=?2 AND operation=?3)",
        params![
            sql_id(pin.train.0)?,
            sql_id(pin.generation)?,
            json(&Operation::Attribute(os))?
        ],
        |row| row.get(0),
    )?)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn begin(
    tx: &Transaction<'_>,
    mutation: &Mutation,
    sources: &[Commit],
    result: &ResultKey,
    owner: &TicketId,
    os: Os,
    now: Timestamp,
) -> Result<bool> {
    let (record, op) = authorize(tx, &mutation.lease, now)?;
    let Operation::RevertTrain(source) = op else {
        return Err(reject("only a train revert can defer a landing"));
    };
    let pin = &record.pin;
    if record.broken_build.as_ref() != Some(result) && record.defer_at.is_none_or(|at| now < at) {
        return Err(reject("the train repair window is still open"));
    }
    let owners = repairs::owners(tx, pin.train)?;
    let attributed = owners.iter().any(|(id, r)| {
        id == owner
            && r.evidence.iter().any(|s| {
                s.pin == *pin
                    && s.platform == os
                    && s.result.as_ref() == Some(result)
                    && s.culprit() == Some(&source)
            })
    });
    let members = groups(tx, pin.train)?;
    if !attributed
        || sources.first() != Some(&source)
        || members
            .iter()
            .filter(|g| sources.contains(&g.receipt) && !g.tickets.is_empty())
            .map(|g| &g.receipt)
            .ne(sources)
    {
        return Err(reject(
            "the revert has no confirmed owner or names an unknown group",
        ));
    }
    if super::journal::record_intent(tx, mutation, None, sources, now)? == super::Intent::Existing {
        return Ok(false);
    }
    for receipt in sources {
        // One commit can undo several culprits. Each stays with the ticket that owns its own
        // failure, and returns only once its own checks pass. The rest depend on a culprit.
        let (owner, evidence) = culprit_of(
            &owners,
            pin,
            os,
            receipt,
            (receipt == &source).then_some(owner),
        )
        .unwrap_or_else(|| (owner.clone(), vec![result.clone()]));
        let decision = Disposition {
            pin: pin.clone(),
            source: receipt.clone(),
            train: Pending,
            staging: Pending,
            owner,
            evidence,
            verified_replacement: None,
        };
        tx.execute("INSERT INTO train_dispositions(train,source,excluded,disposition_json) VALUES (?1,?2,1,?3)",
            params![sql_id(pin.train.0)?, receipt.as_str(), json(&decision)?])?;
    }
    Ok(true)
}

/// The ticket that owns the failures attributed to the landing `receipt` at `pin`, with the
/// failing results, or `None` when no failure was.
fn culprit_of(
    owners: &[(TicketId, repairs::Repair)],
    pin: &Pin,
    os: Os,
    receipt: &Commit,
    primary: Option<&TicketId>,
) -> Option<(TicketId, Vec<ResultKey>)> {
    owners.iter().find_map(|(id, repair)| {
        // The lease identifies the primary owner and one triggering failure. The
        // replacement must pass every failure attributed to it across verifiers.
        let mut owns = false;
        let mut results = Vec::new();
        for seen in &repair.evidence {
            if seen.pin == *pin
                && seen.culprit() == Some(receipt)
                && let Some(result) = &seen.result
            {
                if seen.platform == os && primary.is_none_or(|owner| owner == id) {
                    owns = true;
                }
                if !results.contains(result) {
                    results.push(result.clone());
                }
            }
        }
        owns.then(|| (id.clone(), results))
    })
}

fn update(tx: &Transaction<'_>, d: &Disposition) -> Result<()> {
    tx.execute(
        "UPDATE train_dispositions SET disposition_json=?3 WHERE train=?1 AND source=?2",
        params![sql_id(d.pin.train.0)?, d.source.as_str(), json(d)?],
    )?;
    Ok(())
}

pub(crate) fn pending(
    conn: &Connection,
    record: &Record,
    source: &Commit,
) -> Result<Vec<Disposition>> {
    let decisions = dispositions(conn, record.pin.train)?;
    let removed = decisions
        .iter()
        .find(|d| &d.source == source && d.staging == Pending && matches!(d.train, Removed(_)))
        .ok_or_else(|| reject("no pending staging revert for this source"))?
        .train
        .clone();
    Ok(decisions
        .into_iter()
        .filter(|d| d.train == removed && d.staging == Pending)
        .collect())
}

fn stage(
    tx: &Transaction<'_>,
    record: &Record,
    source: &Commit,
    decision: &BranchDisposition,
) -> Result<()> {
    for mut d in pending(tx, record, source)? {
        d.staging = decision.clone();
        update(tx, &d)?;
    }
    Ok(())
}

pub(crate) fn retain(
    tx: &Transaction<'_>,
    lease: &Lease,
    rejected_at: Option<&Commit>,
    now: Timestamp,
) -> Result<()> {
    let (record, op) = authorize(tx, lease, now)?;
    let Operation::RevertStaging(source) = op else {
        return Err(reject("the lease does not cover a staging revert"));
    };
    if let Some(mut effect) = unfinished(tx, record.pin.train)? {
        let remote = rejected_at
            .ok_or_else(|| reject("observe the staging push before deciding to retain"))?;
        if effect.intent.operation != Operation::RevertStaging(source.clone())
            || effect.intent.lease.pin != lease.pin
            || remote == &effect.intent.target
        {
            return Err(reject("the rejection does not match the staging intent"));
        }
        effect.observed = Some(ignite_core::tipround::shared::train::Observation {
            at: now,
            remote: Some(remote.clone()),
        });
        effect.finalized_at = Some(now);
        tx.execute("UPDATE train_effects SET effect_json=?4 WHERE train=?1 AND generation=?2 AND operation=?3",
            params![sql_id(lease.pin.train.0)?, sql_id(lease.pin.generation)?, json(&effect.intent.operation)?, json(&effect)?])?;
    } else if rejected_at.is_some() {
        return Err(reject("no staging push to settle"));
    }
    stage(tx, &record, &source, &Retained)
}

pub(super) fn finish(tx: &Transaction<'_>, record: &Record, mutation: &Mutation) -> Result<()> {
    let removed = Removed(mutation.target.clone());
    if let Operation::RevertStaging(source) = &mutation.operation {
        return stage(tx, record, source, &removed);
    }
    let Operation::RevertTrain(source) = &mutation.operation else {
        return Err(reject("not a train revert"));
    };
    let decisions = dispositions(tx, record.pin.train)?;
    let Some(primary) = decisions
        .iter()
        .find(|d| &d.source == source && d.pin == record.pin && d.train == Pending)
    else {
        return Ok(());
    };
    let owners = repairs::owners(tx, record.pin.train)?;
    for mut d in decisions.iter().cloned() {
        if d.pin == record.pin
            && d.train == Pending
            && d.staging == Pending
            && (d.owner == primary.owner
                || owners
                    .iter()
                    .any(|(id, r)| *id == d.owner && r.blames(&d.source)))
        {
            d.train = removed.clone();
            update(tx, &d)?;
        }
    }
    Ok(())
}
