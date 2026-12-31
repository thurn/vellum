//! The order in which a sweep of deferred checks (see `after`) runs its families and batches.
//!
//! First come the families that have waited more than half the verdict bound, the longest wait
//! first, then those keyed to a platform, which only its machines can run, then the portable
//! ones, ties by name. The cheapest overdue families go before all of these (see
//! [`quick_families`]). Within a family, the batch whose check has waited longest runs first.
//!
//! A check's wait starts at its newest result, at any input hash, or at its family's oldest
//! verdict as the hub last measured it for the bound, whichever is later. The bound counts a
//! cached result that a promoted `master` reused as a verdict at that promotion, so a check can
//! be hours from the bound though it last ran a day ago. On December 24 the 290,000 `script`
//! checks, reused by a train promoted that morning, sorted before `oracle` for that reason, and
//! families keyed to macOS ran before both however recent their verdicts were. Trains ended the
//! sweeps before `oracle`, which went over 24 hours without a verdict.
//!
//! A check with no recorded result counts as [`UNRECORDED_AGE_S`] old. It has none when it is
//! new, and also when the hub did not answer for its family's records. Until December 23 such a
//! check sorted before every other, and its whole family with it. One sweep that day put 327,200
//! `client-interface` checks first for the sake of 40 new ones. On another machine the read of
//! that family's records timed out in most long sweeps, so the family ran first in those. Trains
//! ended those sweeps before `client-test`, which went over 24 hours without a verdict.
//!
//! The hub's hourly measure says how long each family it covers has waited, so a family's record
//! and costs are read when its turn comes. Only the families the hub has not measured, and the
//! overdue ones when there are several, have their records read before the first check runs. Until December 30 a sweep read the record of every family before it
//! ran any check, and the record of `script`, with 1,419,499 checks, took 863 and 874 seconds in
//! two sweeps that day. Every other family waited for it, and five of them, `client-test` among
//! them, went over 24 hours without a verdict.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::score::BILLIONS_PER_CPU_SECOND;
use ignite_core::time::Timestamp;

use super::super::admission::Scores;
use super::super::families::FamilyBatches;
use super::super::{TipCheck, TipVerifier};
use super::after::{UNRECORDED_AGE_S, measured_verdicts};
use super::select::{billions, family_costs};
use crate::server::Context;

/// How much of the cost of the overdue families may run before the family that has waited
/// longest (see [`quick_families`]). It delays that family by at most this share of the work, or
/// by [`QUICK_CPU_S`] where that is more, and seldom twice: a family that ran is not overdue again
/// for half the verdict bound, so the sweeps until then belong to the large ones.
///
/// It was a tenth until the evening of December 30, 2026. `rust` then owed 6,700 CPU seconds of
/// the 38,700 overdue, and `client-platform-test` and `card-scenarios` had used up the room before
/// it. It waited behind `oracle` and `client-interface`, whose 26,000 CPU seconds no sweep between
/// two trains finishes, and went 30 hours without a verdict.
const QUICK_SHARE: f64 = 0.5;

/// The CPU seconds of overdue families that may always run first, however little is overdue. With
/// so little work, the families run in the order of their waits.
const QUICK_CPU_S: f64 = 7_200.0;

/// A family's or check's place in a sweep; the lowest runs first.
type Place = (u8, Timestamp);

/// The place of `check`, which has waited since `since`.
fn place(check: &TipCheck, since: Timestamp, half_bound: Timestamp) -> Place {
    let turn = match check.key.platform {
        _ if since < half_bound => 0,
        Some(_) => 1,
        None => 2,
    };
    (turn, since)
}

fn half_bound(ctx: &Context) -> Timestamp {
    ctx.clock.now().plus_seconds(-UNRECORDED_AGE_S)
}

impl TipVerifier {
    /// The families of `checks` in the order a sweep of `master` runs them. The only records
    /// read here are those of families the hub has not measured, and those of the overdue
    /// families when there are several, whose costs [`quick_families`] compares.
    pub(in crate::tip) fn sweep_families(
        &self,
        ctx: &Context,
        master: &Commit,
        checks: &[&TipCheck],
    ) -> Vec<String> {
        let measured = measured_verdicts(ctx);
        let half_bound = half_bound(ctx);
        let mut overdue: BTreeSet<&str> = checks
            .iter()
            .map(|check| check.family.as_str())
            .filter(|family| measured.get(*family).is_some_and(|at| *at < half_bound))
            .collect();
        // A family that is overdue alone runs first whatever it costs.
        if overdue.len() < 2 {
            overdue.clear();
        }
        let to_read: Vec<&TipCheck> = checks
            .iter()
            .copied()
            .filter(|check| {
                !measured.contains_key(&check.family) || overdue.contains(check.family.as_str())
            })
            .collect();
        let scores = (!to_read.is_empty())
            .then(|| self.score(ctx, master, master, &to_read))
            .flatten();
        let unmeasured: Vec<&TipCheck> = to_read
            .iter()
            .copied()
            .filter(|check| !measured.contains_key(&check.family))
            .collect();
        let known = checks
            .iter()
            .filter_map(|check| Some((*check, *measured.get(&check.family)?)));
        let waits = waits(scores.as_ref(), &unmeasured, &measured, half_bound);
        let mut places: BTreeMap<&str, Place> = BTreeMap::new();
        for (check, since) in known.chain(unmeasured.iter().copied().zip(waits)) {
            let place = place(check, since, half_bound);
            let first = places.entry(&check.family).or_insert(place);
            *first = place.min(*first);
        }
        let quick = scores.as_ref().map_or_default(|scores| {
            let families = family_costs(scores);
            let claim = ctx.config.tip.claim_seconds;
            quick_families(
                to_read
                    .iter()
                    .filter(|check| overdue.contains(check.family.as_str()))
                    .map(|check| {
                        let cost = billions(scores, check, &families, claim);
                        (check.family.as_str(), cost)
                    }),
            )
        });
        let mut families: Vec<(&str, Place)> = places.into_iter().collect();
        families.sort_by_key(|&(family, place)| (!quick.contains(family), place));
        families
            .into_iter()
            .map(|(family, _)| family.to_owned())
            .collect()
    }

    /// Puts `queued`'s batches in the order of the check in each that has waited longest.
    /// `checks` are the family's checks to run. One batch needs no order, so its family's
    /// record is not read.
    pub(in crate::tip) fn sweep_batches(
        &self,
        ctx: &Context,
        master: &Commit,
        checks: &[&TipCheck],
        queued: &mut FamilyBatches,
    ) {
        if queued.1.len() < 2 {
            return;
        }
        let scores = self.score(ctx, master, master, checks);
        let measured = measured_verdicts(ctx);
        let waits = waits(scores.as_ref(), checks, &measured, half_bound(ctx));
        let since: HashMap<&CheckName, Timestamp> =
            checks.iter().map(|check| &check.check).zip(waits).collect();
        queued.1.sort_by_cached_key(|(batch, names)| {
            let oldest = names.iter().filter_map(|name| since.get(name)).min();
            // A batch with no known check goes last.
            (Reverse(oldest.is_some()), oldest.copied(), *batch)
        });
    }
}

/// When each of `checks` began to wait for a verdict (see the module documentation).
fn waits(
    scores: Option<&Scores>,
    checks: &[&TipCheck],
    measured: &HashMap<String, Timestamp>,
    half_bound: Timestamp,
) -> Vec<Timestamp> {
    let has_history: HashSet<&str> = scores
        .iter()
        .flat_map(|scores| &scores.scoring.checks)
        .filter(|record| record.last_result.is_some())
        .map(|record| record.check.family())
        .collect();
    checks
        .iter()
        .map(|check| {
            let verdict = measured.get(&check.family).copied();
            match scores.and_then(|scores| scores.record(&check.check)?.last_result) {
                Some(newest) => verdict.map_or(newest, |verdict| newest.max(verdict)),
                // The hub did not answer for the family's records, but its measure still says
                // how long the family has waited.
                None if !has_history.contains(check.family.as_str()) => {
                    verdict.unwrap_or(half_bound)
                }
                None => half_bound,
            }
        })
        .collect()
}

/// The families that a sweep runs before the family that has waited longest: the cheapest of
/// `overdue` (each overdue check's family and cost in billions of instructions) that together
/// cost at most [`QUICK_SHARE`] of them all, or [`QUICK_CPU_S`] where that is more.
///
/// On December 30, 2026 the sweeps of three machines spent their time on `oracle` (139,532
/// checks) and `client-interface` (452,566), whose verdicts were an hour or two older than those
/// of `client-corpus-coverage` (43), `client-test` (1,903) and `rust` (10,211). Trains ended
/// each sweep before it reached the three small families, and all five went over 24 hours
/// without a verdict.
fn quick_families<'a>(overdue: impl Iterator<Item = (&'a str, f64)>) -> HashSet<&'a str> {
    let mut costs: BTreeMap<&str, f64> = BTreeMap::new();
    for (family, cost) in overdue {
        *costs.entry(family).or_default() += cost;
    }
    let share = costs.values().sum::<f64>() * QUICK_SHARE;
    let mut room = share.max(QUICK_CPU_S * BILLIONS_PER_CPU_SECOND);
    let mut cheapest: Vec<(&str, f64)> = costs.into_iter().collect();
    cheapest.sort_by(|a, b| a.1.total_cmp(&b.1));
    cheapest
        .into_iter()
        .take_while(|(_, cost)| {
            room -= cost;
            room >= 0.0
        })
        .map(|(family, _)| family)
        .collect()
}

/// Puts the families, and each family's batches, in the order of their first check in
/// `to_run`, which the caller sorted.
pub(in crate::tip) fn callers_order(queue: &mut [FamilyBatches], to_run: &[&TipCheck]) {
    let rank: HashMap<&CheckName, usize> = to_run
        .iter()
        .enumerate()
        .map(|(i, check)| (&check.check, i))
        .collect();
    let first = |names: &[CheckName]| {
        names
            .iter()
            .filter_map(|name| rank.get(name).copied())
            .min()
            .unwrap_or(usize::MAX)
    };
    for (_, batches) in queue.iter_mut() {
        batches.sort_by_cached_key(|(_, names)| first(names));
    }
    queue.sort_by_cached_key(|(_, batches)| {
        let oldest = batches.iter().map(|(_, names)| first(names)).min();
        oldest.unwrap_or(usize::MAX)
    });
}
