//! The required checks a train round gave up on without a verdict.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::RoundBudget;
use ignite_core::tipround::shared::train::Evidence;

use super::super::{TipCheck, TipRun};

/// Adds this round's verdicts for `pending` to `evidence`. A check without one goes to
/// `waiting`, and is counted as unrun in the round's budget. One whose own command gave up on
/// it is also recorded in `evidence.incomplete` (see [`note`]).
pub(super) fn record(
    evidence: &mut Evidence,
    pending: Vec<&TipCheck>,
    verdicts: &HashMap<ResultKey, TipRun>,
    waiting: &mut Vec<CheckName>,
    mut budget: Option<&mut RoundBudget>,
) {
    let mut given_up = Vec::new();
    for check in pending {
        let run = verdicts.get(&check.key);
        match run.map(|v| v.outcome) {
            Some(Outcome::Pass) => evidence.passed.push(check.key.clone()),
            Some(Outcome::Fail) => evidence.failed.push(check.key.clone()),
            _ => {
                if run.is_some_and(gave_up) {
                    given_up.push(check.key.clone());
                }
                waiting.push(check.check.clone());
                if let Some(budget) = budget.as_deref_mut() {
                    *budget.unrun.entry(check.family.clone()).or_default() += 1;
                }
            }
        }
    }
    note(evidence, given_up);
}

/// Whether the check's own command left `run` without a verdict after its retries. A run with
/// no reason was cut short by something outside the check, such as a round that stopped or no
/// free landing tree, so the next round may still answer it.
pub(super) fn gave_up(run: &TipRun) -> bool {
    run.outcome == Outcome::Incomplete && run.reason.is_some()
}

/// Records in `evidence.incomplete` the keys whose run this round ended incomplete after its
/// retries (`gave_up`). A key leaves the list once it has a verdict or is no longer required.
/// A key this round did not run, such as one held off after earlier incomplete runs, keeps its
/// place, because nothing new is known about it.
pub(super) fn note(evidence: &mut Evidence, gave_up: Vec<ResultKey>) {
    let required: HashSet<&ResultKey> = evidence.required.iter().collect();
    let answered: HashSet<&ResultKey> = evidence.passed.iter().chain(&evidence.failed).collect();
    let mut seen = HashSet::new();
    let kept: Vec<ResultKey> = std::mem::take(&mut evidence.incomplete)
        .into_iter()
        .chain(gave_up)
        .filter(|key| required.contains(key) && !answered.contains(key))
        .filter(|key| seen.insert(key.clone()))
        .collect();
    evidence.incomplete = kept;
}

#[cfg(test)]
mod tests {
    use ignite_core::config::Os;
    use ignite_core::tipround::shared::train::{Pin, TrainId};

    use super::*;

    fn key(name: &str) -> ResultKey {
        ResultKey {
            check: name.parse().unwrap(),
            hash: "a".repeat(64).parse().unwrap(),
            platform: Some(Os::Macos),
        }
    }

    #[test]
    fn a_given_up_check_stays_listed_until_it_has_a_verdict() {
        let mut evidence = Evidence {
            pin: Pin {
                train: TrainId(3),
                generation: 1,
                head: "b".repeat(40).parse().unwrap(),
            },
            platform: Os::Macos,
            policy_hash: "c".repeat(64).parse().unwrap(),
            listing_complete: true,
            required: vec![key("oracle:a"), key("oracle:b"), key("rust:c")],
            passed: vec![key("rust:c")],
            failed: Vec::new(),
            dropped_witnesses: Vec::new(),
            deferred: Vec::new(),
            incomplete: Vec::new(),
            failed_listings: Vec::new(),
            listing_failures: std::collections::BTreeMap::new(),
        };
        note(
            &mut evidence,
            vec![key("oracle:a"), key("oracle:b"), key("rust:c")],
        );
        assert_eq!(evidence.incomplete, vec![key("oracle:a"), key("oracle:b")]);

        // The next round holds `oracle:a` off and runs `oracle:b`, which now passes.
        evidence.passed.push(key("oracle:b"));
        note(&mut evidence, Vec::new());
        assert_eq!(evidence.incomplete, vec![key("oracle:a")]);

        // A relisting that no longer requires `oracle:a` drops it.
        evidence.required.retain(|k| *k != key("oracle:a"));
        note(&mut evidence, Vec::new());
        assert!(evidence.incomplete.is_empty());
    }
}
