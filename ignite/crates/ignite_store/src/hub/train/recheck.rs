//! The exclusion of a deferred landing conflicted with later work, so ask whether the landing
//! still fails before holding the train.
//!
//! On December 29, 2026 release train 63 was held from 9:02 AM to 12:39 PM Pacific by a landing
//! whose failure another landing in the same cut had already fixed. Nothing ran the failing check
//! at the train's head until somebody did it by hand. Each platform now runs the deferred
//! landing's original failing checks at that head first. If they pass, the train's journal says
//! so and the train goes on, as after a nomination. It names no landing as the fix, because
//! finding that landing would take a search: the original landing itself is recorded as good at
//! the head. The exclusion still lifts only once every canonical verifier passes the same checks
//! with the rest of the train (see `restoration::verified`). If a check fails, or cannot run, the
//! train is held for the landing's owner, whose ticket is told the result.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::config::Os;
use ignite_core::ids::{Commit, MachineId};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{
    Disposition, ExclusionConflict, Lease, Operation, Recheck, Record, Remedy, RemedyEntry,
    TrainId, recheck::RECHECK_MINUTES, reruns,
};
use rusqlite::{Connection, Transaction, params};

use super::{authorize, decode, failures, journal, live_lease, nomination, reject, restoration};
use super::{save, sql_id};
use crate::Result;

/// The exclusion of `source`, held by `lease`, conflicted at the train's head as `platform` built
/// it. Asks each of `verifiers` for the original failing checks of every landing it covers.
pub(crate) fn begin(
    tx: &mut Transaction<'_>,
    lease: &Lease,
    source: &Commit,
    reason: &str,
    platform: Os,
    verifiers: &BTreeSet<Os>,
    now: Timestamp,
) -> Result<()> {
    let (mut train, _) = authorize(tx, lease, now)?;
    let plan = restoration::plan(tx, train.pin.train)?;
    let mut waiting: BTreeMap<Os, Vec<ResultKey>> = BTreeMap::new();
    let mut obstacle = None;
    for deferred in plan.deferred() {
        if deferred.evidence.is_empty() {
            obstacle = Some(format!("{} records no original failure", deferred.source));
        }
        for key in &deferred.evidence {
            let os = match key.platform {
                Some(os) => os,
                None => failed_on(tx, deferred, key)?.unwrap_or(platform),
            };
            if !verifiers.contains(&os) {
                obstacle = Some(format!(
                    "no verifier of the train runs {} on {os}",
                    key.check
                ));
            }
            let keys = waiting.entry(os).or_default();
            if !keys.contains(key) {
                keys.push(key.clone());
            }
        }
    }
    let conflict = plan
        .deferred()
        .iter()
        .find(|deferred| deferred.source == *source);
    let (Some(deferred), None) = (conflict, &obstacle) else {
        let why = obstacle.unwrap_or_else(|| "its decision is missing".to_owned());
        let reason = format!("{reason}\n\nThe original checks could not run again, because {why}.");
        return nomination::conflicted(tx, lease, source, &reason, now);
    };
    let platforms = waiting.keys().map(|os| os.as_str()).collect::<Vec<_>>();
    train.blocked = Some(format!(
        "The exclusion of {source} conflicts with later work at {}. Its original failing checks \
         run again there on {} before the train is held.",
        train.pin.head,
        platforms.join(", ")
    ));
    train.exclusion_conflict = Some(ExclusionConflict {
        source: source.clone(),
        head: train.pin.head.clone(),
        owner: deferred.owner.clone(),
        reason: reason.to_owned(),
        recheck: Some(Recheck {
            waiting,
            passed: Vec::new(),
            problems: Vec::new(),
            until: now.plus_seconds(f64::from(RECHECK_MINUTES) * 60.0),
        }),
    });
    save(tx, &train)
}

/// The platform that reported the original failure of a portable check, whose key names none.
/// A later train carries the decision under its own pin, so read the first one.
fn failed_on(conn: &Connection, deferred: &Disposition, key: &ResultKey) -> Result<Option<Os>> {
    let first: String = conn.query_row(
        "SELECT disposition_json FROM train_dispositions WHERE source=?1 ORDER BY train LIMIT 1",
        [deferred.source.as_str()],
        |row| row.get(0),
    )?;
    let first: Disposition = decode(&first)?;
    Ok(failures(conn, &first.pin)?
        .into_iter()
        .find(|report| report.failed.contains(key))
        .map(|report| report.platform))
}

/// The platform of `lease` ran its part. `passed` holds the results that passed at the head, and
/// `problems` says why others have no pass.
pub(crate) fn answered(
    tx: &mut Transaction<'_>,
    lease: &Lease,
    passed: &[ResultKey],
    problems: &[String],
    now: Timestamp,
) -> Result<()> {
    let (mut train, operation) = authorize(tx, lease, now)?;
    let Operation::Recheck(os) = operation else {
        return Err(reject("the lease does not cover a recheck"));
    };
    let mut recheck = train
        .recheck()
        .cloned()
        .ok_or_else(|| reject("the train no longer waits for a recheck"))?;
    let owed = recheck
        .waiting
        .remove(&os)
        .ok_or_else(|| reject("this platform owes the train no recheck"))?;
    recheck.problems.extend_from_slice(problems);
    for original in owed {
        match passed.iter().find(|result| reruns(result, &original)) {
            Some(result) => recheck.passed.push(result.clone()),
            None => recheck
                .problems
                .push(format!("{} has no pass on {os}.", original.check)),
        }
    }
    if recheck.waiting.is_empty() {
        return settle(tx, train, &recheck, &lease.writer, now);
    }
    if let Some(conflict) = &mut train.exclusion_conflict {
        conflict.recheck = Some(recheck);
    }
    save(tx, &train)
}

/// Stops waiting for the platforms that did not begin in time. `machine` made the request that
/// found them late.
pub(crate) fn expire(
    tx: &mut Transaction<'_>,
    train: Record,
    machine: &MachineId,
    now: Timestamp,
) -> Result<()> {
    let Some(mut recheck) = train.recheck().filter(|r| now >= r.until).cloned() else {
        return Ok(());
    };
    for os in recheck.waiting.keys() {
        if live_lease(tx, &train.pin, &Operation::Recheck(*os), now)?.is_some() {
            return Ok(());
        }
    }
    for (os, owed) in std::mem::take(&mut recheck.waiting) {
        let checks: Vec<_> = owed.iter().map(|key| key.check.as_str()).collect();
        recheck.problems.push(format!(
            "The {os} verifier did not run {} within {RECHECK_MINUTES} minutes.",
            checks.join(", ")
        ));
    }
    settle(tx, train, &recheck, machine, now)
}

/// Every platform answered. Landings whose failures are all gone return. If there are none, the
/// train is held as it is for a conflict that nobody rechecked. If only some return, the next
/// exclusion covers the others, and holds the train under their own owner if it conflicts too.
fn settle(
    tx: &mut Transaction<'_>,
    mut train: Record,
    recheck: &Recheck,
    machine: &MachineId,
    now: Timestamp,
) -> Result<()> {
    let conflict = train
        .exclusion_conflict
        .take()
        .ok_or_else(|| reject("the train has no conflicting exclusion"))?;
    let plan = restoration::plan(tx, train.pin.train)?;
    let returning = returning(plan.deferred(), &recheck.passed);
    if returning.is_empty() {
        let reason = format!(
            "{}\n\nThe original failing checks ran again at {}, and the failure is still there or \
             could not be ruled out.\n{}",
            conflict.reason,
            train.pin.head,
            recheck.problems.join("\n")
        );
        return nomination::hold(tx, train, &conflict.source, &reason, machine, now);
    }
    for deferred in returning {
        let passed = recheck
            .passed
            .iter()
            .filter(|result| deferred.evidence.iter().any(|key| reruns(result, key)))
            .cloned()
            .collect();
        journal::remedy(
            tx,
            &RemedyEntry {
                remedy: Remedy::Rechecked {
                    source: deferred.source.clone(),
                    passed,
                },
                pin: train.pin.clone(),
                machine: machine.clone(),
                reason: format!(
                    "its exclusion conflicted, and its original failing checks pass at {}",
                    train.pin.head
                ),
                at: now,
            },
        )?;
    }
    train.blocked = None;
    save(tx, &train)
}

/// The landings of `deferred` that can return. A landing undone only because it depends on another
/// records the failure of that other landing, so landings that share a failure return together or
/// not at all.
fn returning<'a>(deferred: &'a [Disposition], passed: &[ResultKey]) -> Vec<&'a Disposition> {
    let (mut returning, mut staying): (Vec<_>, Vec<_>) = deferred.iter().partition(|d| {
        !d.evidence.is_empty()
            && d.evidence
                .iter()
                .all(|key| passed.iter().any(|result| reruns(result, key)))
    });
    while let Some(at) = returning.iter().position(|d: &&Disposition| {
        d.evidence
            .iter()
            .any(|key| staying.iter().any(|s| s.evidence.contains(key)))
    }) {
        staying.push(returning.swap_remove(at));
    }
    returning
}

/// Whether the journal of `train` records that the original checks of `source` passed again.
pub(super) fn passed(conn: &Connection, train: TrainId, source: &Commit) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM train_remedies
           WHERE train=?1 AND json_extract(remedy_json,'$.remedy.rechecked.source')=?2)",
        params![sql_id(train.0)?, source.as_str()],
        |row| row.get(0),
    )?)
}
