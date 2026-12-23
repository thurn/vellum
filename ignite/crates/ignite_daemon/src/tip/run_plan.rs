//! Which checks a tip phase runs and how their verdicts are recorded.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{CachedResult, ResultKey};

use super::verify::count;
use super::{TipCheck, TipRun, TipVerifier, TipWork, meter, settle_runs, verdict};
use crate::server::Context;

/// The checks of one phase that need a run, separating those that must ignore the cache.
#[derive(Clone, Default)]
pub(super) struct RunPlan<'a> {
    pub nightly: Vec<&'a TipCheck>,
    pub queued: Vec<&'a TipCheck>,
    pub recheck: Vec<&'a TipCheck>,
}

impl<'a> RunPlan<'a> {
    /// Splits `recheck` into checks whose family requires an exclusive resource and independent
    /// checks whose family requires none, keeping each group's original order.
    pub(super) fn split_recheck(
        &self,
        exclusive: &HashMap<String, Vec<String>>,
    ) -> (Vec<&'a TipCheck>, Vec<&'a TipCheck>) {
        self.recheck
            .iter()
            .copied()
            .partition(|check| exclusive.contains_key(&check.family))
    }

    /// Moves the checks of `families` into a plan of their own, which runs after the rest.
    pub(super) fn split_last(self, families: &HashSet<String>) -> (Self, Self) {
        let split = |checks: Vec<&'a TipCheck>| -> (Vec<_>, Vec<_>) {
            checks
                .into_iter()
                .partition(|check| !families.contains(&check.family))
        };
        let (nightly, last_nightly) = split(self.nightly);
        let (queued, last_queued) = split(self.queued);
        let (recheck, last_recheck) = split(self.recheck);
        (
            Self {
                nightly,
                queued,
                recheck,
            },
            Self {
                nightly: last_nightly,
                queued: last_queued,
                recheck: last_recheck,
            },
        )
    }

    /// Splits `queued` into checks whose family requires an exclusive resource and independent
    /// checks whose family requires none, keeping each group's original order.
    pub(super) fn split_queued(
        &self,
        exclusive: &HashMap<String, Vec<String>>,
    ) -> (Vec<&'a TipCheck>, Vec<&'a TipCheck>) {
        self.queued
            .iter()
            .copied()
            .partition(|check| exclusive.contains_key(&check.family))
    }
}

/// Exclusive (capacity-one) resources required by each family on this machine.
pub(super) fn exclusive_resources(
    ctx: &Context,
    host: &str,
    work: &dyn TipWork,
) -> HashMap<String, Vec<String>> {
    work.family_resources()
        .into_iter()
        .filter_map(|(family, resources)| {
            let exclusive: Vec<String> = resources
                .into_iter()
                .filter(|name| is_exclusive_resource(ctx, host, name))
                .collect();
            (!exclusive.is_empty()).then_some((family, exclusive))
        })
        .collect()
}

/// The families that compile inside a resource they hold (`[checks] compile_inside`). Their one
/// command uses every core it is granted for as long as it runs, so a train runs them last.
pub(super) fn compiling_inside(ctx: &Context, work: &dyn TipWork) -> HashSet<String> {
    work.family_resources()
        .into_iter()
        .filter(|(_, resources)| ctx.config.checks.compiles_inside(resources))
        .map(|(family, _)| family)
        .collect()
}

fn is_exclusive_resource(ctx: &Context, host: &str, name: &str) -> bool {
    if ctx.config.resources.contains_key(name) {
        return false;
    }
    ctx.config
        .machine(host)
        .and_then(|machine| machine.resources.get(name).copied())
        .unwrap_or(1)
        == 1
}

impl TipVerifier {
    pub(super) fn plan_runs<'a>(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        checks: impl Iterator<Item = (&'a TipCheck, Option<CachedResult>)>,
        verdicts: &mut HashMap<ResultKey, TipRun>,
    ) -> RunPlan<'a> {
        let now = ctx.clock.now();
        self.rechecked.retain(|(commit, _)| commit == tip);
        let mut plan = RunPlan::default();
        let mut planned = Vec::new();
        for (check, hit) in checks {
            planned.push(check);
            let held = self
                .held_off
                .get(&check.key)
                .is_some_and(|until| now < *until);
            let train = ctx.config.effective_train().is_some();
            match hit.filter(|hit| {
                check.reuse
                    && (!train
                        || hit.outcome == Outcome::Pass
                        || (hit.outcome == Outcome::Fail && !held))
            }) {
                // A failure is run again once at each tip before it holds `master`, whoever
                // stored it: another machine's may be a fault of that machine, and this one's
                // may come from stale machine-local state that differed at an earlier tip. The
                // rerun's result is stored over it, and stands for the rest of this tip's rounds.
                Some(hit)
                    if hit.outcome == Outcome::Fail
                        && check.runnable
                        && !held
                        && (train
                            || hit.machine != ctx.machine
                            || self.rechecked.insert((tip.clone(), check.key.clone()))) =>
                {
                    plan.recheck.push(check);
                }
                Some(hit) => {
                    verdicts.insert(check.key.clone(), cached_verdict(check, hit));
                }
                None if held => {}
                None if check.runnable && check.reuse => plan.queued.push(check),
                None if check.runnable => plan.recheck.push(check),
                None => {}
            }
        }
        self.record_cached(ctx, tip, planned, &plan.queued, &plan.recheck);
        plan
    }

    pub(super) fn run_rechecks(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        checks: &[TipCheck],
        recheck: &[&TipCheck],
        verdicts: &mut HashMap<ResultKey, TipRun>,
        tally: &mut meter::Tally,
    ) {
        if !recheck.is_empty() {
            let names: Vec<CheckName> = recheck.iter().map(|check| check.check.clone()).collect();
            // Cached failures are run again before `master` moves.
            let runs = self.work.run(ctx, tip, &names, true, true);
            self.record_runs(checks, runs, verdicts, tally);
        }
    }

    pub(super) fn record_runs(
        &mut self,
        checks: &[TipCheck],
        runs: Vec<TipRun>,
        verdicts: &mut HashMap<ResultKey, TipRun>,
        tally: &mut meter::Tally,
    ) {
        tally.ran = tally.ran.saturating_add(count(runs.len()));
        settle_runs(checks, runs, verdicts, &mut self.own_outputs);
    }
}

/// Turns a cached hub result into a tip verdict, carrying the stored failure tail when present so
/// a regression filed by another machine quotes the failure's output instead of only a remote path.
pub(super) fn cached_verdict(check: &TipCheck, hit: CachedResult) -> TipRun {
    let output = match (hit.outcome, hit.tail, hit.output) {
        (Outcome::Fail, Some(tail), Some(path)) => Some(format!(
            "{tail}\n\nThe failing run saved its output on {} at {path}.",
            hit.machine
        )),
        (Outcome::Fail, Some(tail), None) => Some(tail),
        (_, _, output) => output,
    };
    verdict(check, hit.outcome, output)
}
