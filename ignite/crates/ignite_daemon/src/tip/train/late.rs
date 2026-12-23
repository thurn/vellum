//! The obligations of a round that starts past its train's deadline.
//!
//! Past the deadline, the train ships what it has proved. Only builds, protected checks, checks
//! whose own file the train edits, failures of this train in any generation and rechecks of
//! replacements for excluded landings are forced. A check that already passed at this head keeps
//! its verdict. Unanswered checks from earlier rounds, witnesses and displaced catches are
//! deferred, and no check is selected by value.
//!
//! So the selection needs no value or cost, and reads no family's record from the hub. It used
//! to score every listed check first. On December 23 the second generation of release train 31
//! read the records of 18 families for 19.4 minutes, required 133 checks and deferred 384,756.
//! The cost estimates that measure the generation's pace are made later, and only for the checks
//! the round runs (see [`TipVerifier::estimate_unscored`]).

use std::collections::{BTreeMap, HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::Evidence;

use super::super::{TipCheck, TipVerifier};
use super::Attempt;
use super::select::{Selected, billions, by_reason, family_costs};
use crate::server::Context;

impl TipVerifier {
    /// Splits `checks` as the module documentation says. `edited` names the checks whose own
    /// file the train edits.
    pub(super) fn split_late(
        &self,
        ctx: &Context,
        attempt: &Attempt,
        evidence: &Evidence,
        edited: &HashSet<CheckName>,
        checks: Vec<TipCheck>,
    ) -> Selected {
        let failed = attempt.forced_failures(evidence);
        let passed: HashSet<&ResultKey> = evidence.passed.iter().collect();
        let mut reasons: BTreeMap<&str, usize> = BTreeMap::new();
        let mut kept = 0;
        let keep: Vec<bool> = checks
            .iter()
            .map(|check| {
                let reason = if failed.contains(&check.check) {
                    "failed"
                } else if check.is_build() {
                    "builds"
                } else if ctx.config.rules.protects_by_name(check.check.as_str()) {
                    "protected"
                } else if edited.contains(&check.check) {
                    "edited"
                } else {
                    let settled = passed.contains(&check.key);
                    kept += usize::from(settled);
                    return settled;
                };
                *reasons.entry(reason).or_default() += 1;
                true
            })
            .collect();
        let after_master = self.work.after_master_families();
        let witnesses =
            self.nightly_witnesses(&checks, &keep, |check| after_master.contains(&check.family));
        let selected = Selected::new(checks, &keep, witnesses, HashMap::new());
        selected.log(
            evidence,
            &format!(
                "{} forced [{}], {kept} kept from earlier rounds, past the train's deadline, so \
                 none by value",
                reasons.values().sum::<usize>(),
                by_reason(&reasons)
            ),
        );
        selected
    }

    /// Estimates the cost of each of `asked`, the checks the round has run or is about to, that
    /// the selection left without an estimate because it was made past the deadline. The hub's
    /// admission has just read the records of the same families, so this reads the kept copies. A check the hub
    /// cannot score stays without an estimate.
    pub(super) fn estimate_unscored<'a>(
        &mut self,
        ctx: &Context,
        base: &Commit,
        tip: &Commit,
        asked: impl Iterator<Item = &'a TipCheck>,
    ) {
        let Some(attempt) = self.train.as_ref() else {
            return;
        };
        let unscored: Vec<&TipCheck> = asked
            .filter(|check| !attempt.estimates.contains_key(&check.check))
            .collect();
        if unscored.is_empty() {
            return;
        }
        let Some(mut scores) = self.score(ctx, base, tip, &unscored) else {
            return;
        };
        // A share spreads its family's start-up over the checks scored together. Over these few
        // it would charge each of them a large part of the start-up that `billions` adds itself.
        for record in &mut scores.scoring.checks {
            record.share = None;
        }
        let families = family_costs(&scores);
        let claim = ctx.config.tip.claim_seconds;
        let estimates: Vec<(CheckName, f64)> = unscored
            .iter()
            .map(|check| {
                let cost = billions(&scores, check, &families, claim);
                (check.check.clone(), cost)
            })
            .collect();
        if let Some(attempt) = self.train.as_mut() {
            attempt.estimates.extend(estimates);
        }
    }
}
