//! Verifier attempts run inside a train lease. Partial listings and completed
//! checks survive a restart. A terminal attempt cannot release the train.

use ignite_core::config::Os;
use ignite_core::ids::CheckName;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{Action, Evidence, Lease, Operation, Phase, Record};
use ignite_core::tipround::shared::{Command, Reply};
use rusqlite::{Connection, Transaction};
use std::collections::{HashMap, HashSet};

use ignite_core::protocol::hub::ResultKey;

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

/// Stores a verifier's evidence and, once every verifier has finished, moves the train on.
/// Returns why the hub left some of the evidence's checks out (see [`validate`]).
pub(super) fn report(
    tx: &Transaction<'_>,
    state: &mut State,
    os: Os,
    action: &Action,
    now: Timestamp,
) -> Result<Vec<String>> {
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
    let (evidence, refused) = validate(tx, state, os, evidence)?;
    if !refused.is_empty() {
        eprintln!(
            "ignite hub: train {} generation {} kept {os}'s evidence without some checks: {}",
            lease.pin.train.0,
            lease.pin.generation,
            refused.join("; ")
        );
    }
    store_evidence(tx, os, lease, &evidence, *relisted, now)?;
    settle(tx, state, os, lease, &record, &evidence, now)?;
    Ok(refused)
}

/// Stores the evidence of a round in which a build check failed, and starts the repair of that
/// build at once. Returns what the hub left out of the evidence, as [`report`] does.
pub(super) fn report_broken_build(
    tx: &Transaction<'_>,
    state: &State,
    os: Os,
    action: &Action,
    now: Timestamp,
) -> Result<Vec<String>> {
    let Action::BrokenBuild {
        lease,
        evidence,
        build,
        relisted,
    } = action
    else {
        return Err(reject("the action carries no broken build"));
    };
    if !state.status.policy.builds.contains(build.check.family())
        || !evidence.failed.contains(build)
    {
        return Err(reject("the build has no failed result"));
    }
    // The lease first, as in `report`: a new policy revokes it.
    train::authorize(tx, lease, now)?;
    let (evidence, refused) = validate(tx, state, os, evidence)?;
    store_evidence(tx, os, lease, &evidence, *relisted, now)?;
    train::deferral::broken(tx, lease, build, now)?;
    Ok(refused)
}

/// Stores `evidence` for the lease's generation. `relisted` evidence replaces the obligations
/// the hub holds, and other evidence may only add to them.
///
/// Every report goes through here. A round's failed build is reported by its own action, which
/// used to ignore `relisted`. On December 26 a round of release train 50 had both a failed build
/// and 27 checks listed under new input hashes, and the hub refused its 14,469 verdicts.
fn store_evidence(
    tx: &Transaction<'_>,
    os: Os,
    lease: &Lease,
    evidence: &Evidence,
    relisted: bool,
    now: Timestamp,
) -> Result<()> {
    if relisted {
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
    Ok(())
}

/// Moves the train on once `evidence`, which the hub has stored, completes the last verifier.
fn settle(
    tx: &Transaction<'_>,
    state: &mut State,
    os: Os,
    lease: &Lease,
    record: &Record,
    evidence: &Evidence,
    now: Timestamp,
) -> Result<()> {
    if !evidence.listing_complete
        || evidence.passed.len() + evidence.failed.len() != evidence.required.len()
    {
        // The verdicts the slice's reservations paid for are saved, so the verifier may reserve
        // its next slice under the same lease, as a new round's claim would let it. Before, a
        // round that used up its slice had to end, and the next round paid for listing, cache
        // lookups and another upload again: train 5's first generation took 27 rounds over 6.5
        // hours, and after the second round each added only 700 to 17,000 verdicts.
        state.observe_costs(tx)?;
        state.settle_slice(os);
        return Ok(());
    }
    state.observe_costs(tx)?;
    state.status.completed.insert(os);
    state.attempts.remove(&os);
    state.settle_slice(os);
    if !try_settle(tx, state, record, now)? {
        return train::release(tx, lease, now);
    }
    Ok(())
}

/// Moves a verifying train to `Promoting` or `Repairing` once every canonical verifier has
/// finished and no staging replay or unfinished push holds the transition.
///
/// Verification may run alongside a staging replay (`Operation::Propagate`), so the last
/// verifier can finish before the replay does. Keeping its evidence and waiting here avoids
/// refusing valid evidence; when the replay later finishes, calling `try_settle` again advances
/// the train without re-verifying.
pub(super) fn try_settle(
    tx: &Transaction<'_>,
    state: &mut State,
    record: &Record,
    now: Timestamp,
) -> Result<bool> {
    if record.phase != Phase::Verifying {
        return Ok(false);
    }
    let verifiers = state.status.policy.train_verifiers();
    if !verifiers.keys().all(|p| state.status.completed.contains(p)) {
        return Ok(false);
    }
    let policy_hash = train::policy_hash::current(tx, &state.status.policy)?;
    // Only an owed check and a train past its deadline ask what was deferred.
    let all = if !record.owed.is_empty() || train::deadline::past(tx, record, now)? {
        train::evidence_with_deferred(tx, &record.pin)?
    } else {
        train::evidence(tx, &record.pin)?
    };
    let mut obligations = HashSet::new();
    if all.len() != verifiers.len()
        || all.iter().any(|report| {
            !verifiers.contains_key(&report.platform)
                || report.policy_hash != policy_hash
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
    let mut missing = missing_witnesses(tx, state, record, &all, now)?;
    let switched_off = train::switch_offs::checks(tx, record.pin.train)?;
    missing.extend(train::owed::deferred(record, &all, &switched_off));
    if !missing.is_empty() {
        reopen(state, &all, &missing);
        eprintln!(
            "ignite hub: train {} generation {} is missing displaced or owed checks ({} in all, such as \
             {}); its verifiers list the head again",
            record.pin.train.0,
            record.pin.generation,
            missing.len(),
            missing
                .iter()
                .take(3)
                .map(CheckName::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        );
        return Ok(false);
    }
    let phase = if all.iter().any(|e| !e.failed.is_empty()) {
        Phase::Repairing
    } else {
        if all.iter().all(|e| e.required.is_empty()) {
            return Err(reject("no train obligations were listed"));
        }
        Phase::Promoting
    };
    let holds = train::holds::Holds::read(tx, record)?;
    if holds.push.is_some() || (phase == Phase::Promoting && holds.promotion()) {
        return Ok(false);
    }
    if phase == Phase::Promoting {
        train::restoration::verified(tx, record, &all)?;
    }
    train::advance_phase(tx, &record.pin, phase, now)?;
    Ok(true)
}

/// The checks whose failure a landing in the train displaced, or that an audit graduated, which
/// no verifier's evidence accounts for.
///
/// A witness is named as it was when its landing was gated. A later commit in the train can
/// rename or delete it, and a verifier whose complete listing of the family no longer names it
/// reports it in `dropped_witnesses` instead of listing it. Counting only the listed names
/// refused release train 3 for good on December 16, after every check passed. A verifier also
/// reports there the witnesses of families that run only after `master` moves.
///
/// A check upkeep switched off for this train is left out of every later listing by design, so
/// the train ships without it. A repair's witnesses name exactly such failing checks, and
/// refusing them refused release train 4 for good on December 16.
///
/// Past `[train] deadline_minutes` the verifier forces only builds, protected, edited and
/// failing checks, and sends witnesses with the other deferred checks, which run on `master`
/// after it moves. Requiring them anyway refused release train 6 for good on December 17, after
/// every check it required passed.
fn missing_witnesses(
    tx: &Transaction<'_>,
    state: &State,
    record: &Record,
    all: &[Evidence],
    now: Timestamp,
) -> Result<Vec<CheckName>> {
    let required = super::super::witnesses::for_attempt(tx, state)?;
    if required.is_empty() {
        return Ok(vec![]);
    }
    let past = train::deadline::past(tx, record, now)?;
    let switched_off = train::switch_offs::checks(tx, record.pin.train)?;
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
    Ok(required
        .into_iter()
        .filter(|name| !listed.contains(name))
        .collect())
}

/// Every verifier finished, but no evidence accounts for some displaced checks (see
/// [`missing_witnesses`]). A verifier learns the displaced checks when its round begins, so one
/// that began before the hub knew of a check never listed it. Refusing the last verifier's
/// evidence threw away its whole round (train 4 generation 8 on December 16 lost 23 minutes and
/// every verdict of the round) and the next round was refused the same way. The hub keeps the
/// evidence and asks again instead: each verifier that lists the check's family (or every
/// verifier, when none does) is no longer complete, so its next round begins afresh, learns the
/// check and lists it, keeping every verdict it already reported.
fn reopen(state: &mut State, all: &[Evidence], missing: &[CheckName]) {
    for check in missing {
        let family = check.family();
        let owners: Vec<_> = all
            .iter()
            .filter(|e| e.required.iter().any(|k| k.check.family() == family))
            .map(|e| e.platform)
            .collect();
        if owners.is_empty() {
            state.status.completed.clear();
            return;
        }
        for os in owners {
            state.status.completed.remove(&os);
        }
    }
}

/// Checks `evidence` against the policy and the verifier's lease. Evidence for another platform
/// or listed under another policy is refused whole, since none of it holds. A fault in single
/// checks leaves those checks out instead and the rest is kept: on December 16 four rounds of
/// train 4 generation 3 were refused whole because one `client-test` key was wrong, and each
/// threw away every verdict of its round. Returns the evidence the hub keeps and, for each
/// fault, a sentence saying what it left out.
pub(super) fn validate(
    conn: &Connection,
    state: &State,
    os: Os,
    evidence: &Evidence,
) -> Result<(Evidence, Vec<String>)> {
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
    if policy.full_train && !evidence.deferred.is_empty() {
        return refuse("full validation requires every listed check before promotion".into());
    }
    let mut kept = evidence.clone();
    let mut refused = Vec::new();
    // A key for another platform is that platform's obligation, which its own verifier lists.
    let foreign: Vec<_> = kept
        .required
        .iter()
        .filter(|k| k.platform.is_some_and(|p| p != os))
        .cloned()
        .collect();
    note(
        &mut refused,
        "required checks were for another platform",
        &foreign,
    );
    let foreign: HashSet<_> = foreign.into_iter().collect();
    kept.forget(|k| foreign.contains(k));
    // One check (on one platform) is one obligation. A second key for it, such as the same check
    // under another input hash, is dropped, keeping a failure over a pass over no verdict.
    let failed: HashSet<_> = kept.failed.iter().cloned().collect();
    let passed: HashSet<_> = kept.passed.iter().cloned().collect();
    let rank = |k: &ResultKey| (!failed.contains(k), !passed.contains(k));
    let mut best: HashMap<_, &ResultKey> = HashMap::new();
    for key in &kept.required {
        let slot = best.entry((&key.check, key.platform)).or_insert(key);
        if rank(key) < rank(slot) {
            *slot = key;
        }
    }
    let keep: HashSet<ResultKey> = best.into_values().cloned().collect();
    let mut seen = HashSet::new();
    let twice: Vec<_> = kept
        .required
        .iter()
        .filter(|k| !keep.contains(k) || !seen.insert(*k))
        .cloned()
        .collect();
    note(&mut refused, "required checks were listed twice", &twice);
    if !twice.is_empty() {
        let mut seen = HashSet::new();
        kept.required
            .retain(|k| keep.contains(k) && seen.insert(k.clone()));
        kept.forget(|k| !keep.contains(k));
    }
    let required: HashSet<_> = kept.required.iter().cloned().collect();
    let both: Vec<_> = kept
        .deferred
        .iter()
        .filter(|k| required.contains(k))
        .cloned()
        .collect();
    note(
        &mut refused,
        "checks were both required and deferred, and stay required",
        &both,
    );
    kept.deferred.retain(|k| !required.contains(k));
    for (list, keys) in [("passed", &mut kept.passed), ("failed", &mut kept.failed)] {
        let mut seen = HashSet::new();
        let before = keys.clone();
        keys.retain(|k| seen.insert(k.clone()));
        if keys.len() < before.len() {
            refused.push(format!("its {list} list named a check twice"));
        }
    }
    // A key that both passed and failed is not a fault of the listing but of the verdicts, and
    // `save_evidence` still refuses it whole rather than guess which verdict holds.
    Ok((kept, refused))
}

fn note(refused: &mut Vec<String>, what: &str, keys: &[ResultKey]) {
    if let Some(first) = keys.first() {
        refused.push(format!("{} {what}, such as {}", keys.len(), first.check));
    }
}
