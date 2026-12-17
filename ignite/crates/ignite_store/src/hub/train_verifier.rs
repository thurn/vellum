//! Verifier attempts run inside a train lease. Partial listings and completed
//! checks survive a restart. A terminal attempt cannot release the train.

use ignite_core::config::Os;
use ignite_core::ids::CheckName;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Action, Evidence, Lease, Operation, Phase, Record};
use ignite_core::tipround::shared::{Command, Reply};
use rusqlite::{Connection, Transaction};
use std::collections::HashSet;

use super::super::{State, dispatch};
use super::{reject, train};
use crate::Result;

pub(super) fn verify(
    tx: &Transaction<'_>,
    state: &mut State,
    os: Os,
    lease: &Lease,
    request: &Command,
    now: Timestamp,
) -> Result<Reply> {
    let (record, operation) = train::authorize(tx, lease, now)?;
    if record.phase != Phase::Verifying || operation != Operation::Verify(os) {
        return Err(reject("a current train verification lease is required"));
    }
    let command = state.checked(request)?;
    let head = &lease.pin.head;
    state.require_active(head, os)?;
    match command {
        Command::Begin { commit, platform }
            if *platform == os && commit == head && !state.attempts.contains_key(&os) => {}
        Command::OffBuilds { .. } => {}
        Command::Probe { platform, .. }
            if *platform == os && matches!(request, Command::Attempt { .. }) => {}
        Command::BuildPassed {
            commit, platform, ..
        }
        | Command::Reserve {
            commit, platform, ..
        }
        | Command::Evidence {
            commit, platform, ..
        }
        | Command::Waiting { commit, platform }
        | Command::Blocked {
            commit, platform, ..
        }
        | Command::Finished {
            commit, platform, ..
        } if *platform == os && commit == head && matches!(request, Command::Attempt { .. }) => {}
        _ => return Err(reject("this request cannot run under the train lease")),
    }
    if matches!(
        command,
        Command::Probe { .. }
            | Command::Reserve { .. }
            | Command::Blocked { .. }
            | Command::Finished { .. }
    ) {
        state.observe_costs(tx)?;
    }
    if matches!(command, Command::Blocked { .. } | Command::Finished { .. }) {
        // The host can retry a missing listing or an exhausted batch. Only
        // exact train evidence, never a legacy terminal report, settles it.
        state.settle_slice(os);
        state.attempts.remove(&os);
        state.uncached_passes.remove(&os);
        state.waiting_on_peers.remove(&os);
        train::release(tx, lease, now)?;
        return Ok(Reply::default());
    }
    dispatch(tx, state, Some(&lease.writer), command, now)
}

pub(super) fn report(
    tx: &Transaction<'_>,
    state: &mut State,
    os: Os,
    action: &Action,
    now: Timestamp,
) -> Result<()> {
    let Action::Evidence {
        lease,
        evidence,
        relisted,
    } = action
    else {
        return Err(reject("the action carries no train evidence"));
    };
    // The lease comes first. Publishing a new policy starts a new generation and revokes the
    // lease, so evidence listed under the old policy is the train moving on, which the
    // verifier's next round follows. Checked after the hash, it read as a policy mismatch, and
    // the daemon filed it as a fault in Ignite.
    let (record, _) = train::authorize(tx, lease, now)?;
    validate(tx, state, os, evidence)?;
    if *relisted {
        let change = train::relist_evidence(tx, lease, evidence, now)?;
        let examples: Vec<_> = change
            .removed
            .iter()
            .take(5)
            .map(|k| format!("{} {}", k.check, &k.hash.as_str()[..10]))
            .collect();
        eprintln!(
            "ignite hub: train {} generation {} relisted {os}: {} obligations removed ({}), {} added",
            lease.pin.train.0,
            lease.pin.generation,
            change.removed.len(),
            examples.join(", "),
            change.added,
        );
    } else {
        train::save_evidence(tx, lease, evidence, now)?;
    }
    if !evidence.listing_complete
        || evidence.passed.len() + evidence.failed.len() != evidence.required.len()
    {
        return Ok(());
    }
    state.observe_costs(tx)?;
    state.status.completed.insert(os);
    state.attempts.remove(&os);
    state.settle_slice(os);
    let verifiers = state.status.policy.train_verifiers();
    if !verifiers.keys().all(|p| state.status.completed.contains(p)) {
        return train::release(tx, lease, now);
    }
    let all = train::evidence(tx, &lease.pin)?;
    let mut obligations = HashSet::new();
    if all.len() != verifiers.len()
        || all.iter().any(|report| {
            !verifiers.contains_key(&report.platform)
                || report.policy_hash != evidence.policy_hash
                || !report.listing_complete
                || report.passed.len() + report.failed.len() != report.required.len()
                || report
                    .required
                    .iter()
                    .any(|key| !obligations.insert((&key.check, key.platform)))
        })
    {
        return Err(reject("incomplete or conflicting canonical train evidence"));
    }
    require_witnesses(tx, state, lease, &record, &all, now)?;
    let phase = if all.iter().any(|e| !e.failed.is_empty()) {
        Phase::Repairing
    } else {
        if all.iter().all(|e| e.required.is_empty()) {
            return Err(reject("no train obligations were listed"));
        }
        let (record, _) = train::authorize(tx, lease, now)?;
        train::restoration::verified(tx, &record, &all)?;
        Phase::Promoting
    };
    train::set_phase(tx, lease, phase, now)
}

/// Refuses evidence that leaves out a check whose failure a landing in the train displaced, or
/// one an audit graduated, unless the verifiers account for it another way.
///
/// A witness is named as it was when its landing was gated. A later commit in the train can
/// rename or delete it, and a verifier whose complete listing of the family no longer names it
/// reports it in `dropped_witnesses` instead of listing it. Counting only the listed names
/// refused release train 3 for good on December 16, after every check passed.
///
/// A check upkeep switched off for this train is left out of every later listing by design, so
/// the train ships without it. A repair's witnesses name exactly such failing checks, and
/// refusing them refused release train 4 for good on December 16.
///
/// Past `[train] deadline_minutes` the verifier forces only builds, protected, edited and
/// failing checks, and sends witnesses with the other deferred checks, which run on `master`
/// after it moves. Requiring them anyway refused release train 6 for good on December 17, after
/// every check it required passed.
fn require_witnesses(
    tx: &Transaction<'_>,
    state: &State,
    lease: &Lease,
    record: &Record,
    all: &[Evidence],
    now: Timestamp,
) -> Result<()> {
    let required = super::super::witnesses::for_attempt(tx, state)?;
    if required.is_empty() {
        return Ok(());
    }
    let past = train::deadline::past(tx, record, now)?;
    let switched_off = train::switch_offs::checks(tx, lease.pin.train)?;
    let listed: HashSet<_> = all
        .iter()
        .flat_map(|e| {
            let deferred = e.deferred.iter().filter(|_| past).map(|k| &k.check);
            e.required
                .iter()
                .map(|k| &k.check)
                .chain(&e.dropped_witnesses)
                .chain(deferred)
        })
        .chain(&switched_off)
        .collect();
    let missing: Vec<_> = required
        .iter()
        .filter(|name| !listed.contains(name))
        .map(CheckName::as_str)
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(reject(&format!(
        "the train listing is missing a displaced check ({} in all, such as {})",
        missing.len(),
        missing[..missing.len().min(3)].join(", ")
    )))
}

pub(super) fn validate(
    conn: &Connection,
    state: &State,
    os: Os,
    evidence: &Evidence,
) -> Result<()> {
    let policy = &state.status.policy;
    let refuse = |why: String| {
        Err(reject(&format!(
            "train evidence does not match the current policy or verifier: {why}"
        )))
    };
    if evidence.platform != os {
        return refuse(format!(
            "it is for {} but the lease verifies {os}",
            evidence.platform
        ));
    }
    if evidence.policy_hash != train::policy_hash::current(conn, policy)? {
        return refuse("it was listed under another train policy".into());
    }
    if let Some(key) = evidence
        .required
        .iter()
        .find(|k| k.platform.is_some_and(|p| p != os))
    {
        return refuse(format!("it requires {} on another platform", key.check));
    }
    let mut seen = HashSet::new();
    if let Some(key) = evidence
        .required
        .iter()
        .find(|k| !seen.insert((&k.check, k.platform)))
    {
        return refuse(format!(
            "it requires {} more than once ({} of {} required checks are distinct)",
            key.check,
            evidence
                .required
                .iter()
                .map(|k| (&k.check, k.platform))
                .collect::<HashSet<_>>()
                .len(),
            evidence.required.len()
        ));
    }
    let required: HashSet<_> = evidence.required.iter().collect();
    if let Some(key) = evidence.deferred.iter().find(|k| required.contains(k)) {
        return refuse(format!("it both requires and defers {}", key.check));
    }
    for (list, keys) in [("passed", &evidence.passed), ("failed", &evidence.failed)] {
        let mut seen = HashSet::new();
        if let Some(key) = keys.iter().find(|k| !seen.insert(*k)) {
            return refuse(format!("its {list} list holds {} twice", key.check));
        }
    }
    Ok(())
}
