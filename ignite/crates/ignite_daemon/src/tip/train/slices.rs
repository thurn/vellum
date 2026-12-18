//! A train round runs its generation's checks in slices of the hub's CPU allowance.
//!
//! The hub admits a verifier's checks only up to its share of `[candidate] budget_cpu_minutes`
//! (a slice), and the round leaves the rest without a verdict. Before, the round then ended, and
//! the next round paid the fixed cost of a round again: listing every family, looking up every
//! listed key in the results cache, scoring the checks, and uploading the evidence. Train 5's
//! first generation took 27 rounds over 6.5 hours; after the first two, each round lasted about
//! 10 minutes and added only 700 to 17,000 verdicts.
//!
//! Now a round whose admission fell short reports the evidence it has, which settles its slice
//! at the hub, and plans the checks still without a verdict again under the same lease, until
//! the hub admits everything, a slice adds no verdict (as with a hub that does not settle a
//! slice on incomplete evidence), a build check fails, or the report is refused.

use std::collections::{BTreeMap, HashMap, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::hub::{CachedResult, ResultKey};
use ignite_core::tipround::shared::BuildRepair;
use ignite_core::tipround::shared::train::{Action, Evidence};
use ignite_core::traits::Result;

use super::super::families::RunPhase;
use super::super::run_plan::RunPlan;
use super::super::verify::count;
use super::super::{TipCheck, TipRun, TipVerifier, cache, meter};
use super::{incomplete, require_running, send};
use crate::server::Context;

/// What a train round runs: the generation's listed checks and what it knows about them.
pub(super) struct Slices<'a> {
    pub base: &'a Commit,
    pub tip: &'a Commit,
    pub checks: &'a [TipCheck],
    pub cached: Vec<Option<CachedResult>>,
    pub repairs: &'a BTreeMap<CheckName, BuildRepair>,
    /// The families that could not be listed, which wait whatever the round runs.
    pub unlisted: Vec<CheckName>,
}

impl TipVerifier {
    /// Runs the checks of `slices` without a verdict in `evidence`, one slice of the hub's
    /// allowance after another (see the module documentation), and returns the checks left
    /// waiting.
    pub(super) fn verify_slices(
        &mut self,
        ctx: &Context,
        slices: Slices<'_>,
        evidence: &mut Evidence,
        tally: &mut meter::Tally,
    ) -> Result<Vec<CheckName>> {
        let Slices {
            base,
            tip,
            checks,
            mut cached,
            repairs,
            unlisted,
        } = slices;
        let mut first = true;
        let mut ran = 0;
        // The round's obligations were selected when it began (see `select_train`). Past the
        // deadline a selection forces only builds, protected, edited and failing checks, but one
        // made before it keeps every earlier obligation. Train 11's third generation began 11
        // minutes before its deadline, kept 25,281 checks, and its round went on running the
        // 17,163 without a verdict for about two hours past the deadline. A round selected before
        // the deadline now ends after the slice in which it passes, and the next round selects
        // again under the deadline's rule, keeping every verdict.
        let deadline = self.train.as_ref().and_then(|attempt| attempt.deadline);
        let selected_past = super::select::past_deadline(deadline, ctx.clock.now());
        let mut estimated: Vec<CheckName> = Vec::new();
        loop {
            let settled = settled_keys(evidence);
            let pending = checks
                .iter()
                .zip(std::mem::take(&mut cached))
                .filter(|(c, _)| !settled.contains(&c.key));
            let planning = ctx.clock.now();
            let mut verdicts = HashMap::new();
            let mut plan = self.plan_runs(ctx, tip, pending, &mut verdicts);
            if first {
                tally.cached = count(settled.len() + verdicts.len());
                let posting = ctx.clock.now();
                self.report_cached(ctx, evidence, &verdicts);
                tally.phases.since(ctx, "posting", posting);
            }
            let (mut budget, shortfall) = self.admit(ctx, base, tip, &mut plan)?;
            // The generation's measured pace compares the round's wall time with the estimate
            // for every check it ran, in all of its slices.
            estimated.extend(
                plan.recheck
                    .iter()
                    .chain(&plan.queued)
                    .map(|c| c.check.clone()),
            );
            let rate = crate::checks::plan::class_rates(ctx).tip();
            if let Some(attempt) = self.train.as_mut() {
                attempt.estimate_run(rate, estimated.iter());
            }
            tally.phases.since(ctx, "planning", planning);
            let running = ctx.clock.now();
            self.run_slice(ctx, tip, &plan, &mut verdicts, &mut ran, tally)?;
            drop(plan);
            tally.phases.since(ctx, "running", running);
            let recording = ctx.clock.now();
            self.restore_builds(ctx, tip, checks, repairs, &verdicts)?;
            self.note_incomplete(ctx, tip, checks, &verdicts, true);
            let pending: Vec<&TipCheck> = checks
                .iter()
                .filter(|c| !settled.contains(&c.key))
                .collect();
            let mut waiting = unlisted.clone();
            incomplete::record(evidence, pending, &verdicts, &mut waiting, budget.as_mut());
            tally.budget = budget;
            tally.phases.since(ctx, "recording", recording);
            let added = evidence.passed.len() + evidence.failed.len() > settled.len();
            if shortfall.is_none() || !added || self.broke_build(evidence) {
                return Ok(waiting);
            }
            let posting = ctx.clock.now();
            let reported = self.report_slice(ctx, evidence);
            tally.phases.since(ctx, "posting", posting);
            if let Err(error) = reported {
                eprintln!(
                    "ignite: train {} generation {}: the evidence of a slice was not taken, so \
                     the round ends: {error}",
                    evidence.pin.train.0, evidence.pin.generation
                );
                return Ok(waiting);
            }
            if !selected_past && super::select::past_deadline(deadline, ctx.clock.now()) {
                eprintln!(
                    "ignite: train {} generation {} passed its deadline during the round, so the \
                     round ends and the next one selects its obligations again",
                    evidence.pin.train.0, evidence.pin.generation
                );
                return Ok(waiting);
            }
            first = false;
            let settled = settled_keys(evidence);
            // Other machines may have stored results meanwhile, such as helpers running the
            // train's portable batches. Only the keys still without a verdict are looked up.
            let looking = ctx.clock.now();
            cached = cache::lookup_except(ctx, checks, &settled)?;
            tally.phases.since(ctx, "cache lookups", looking);
        }
    }

    /// Runs the checks `plan` admitted and adds the verdicts of their runs to `verdicts`.
    fn run_slice(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        plan: &RunPlan<'_>,
        verdicts: &mut HashMap<ResultKey, TipRun>,
        ran: &mut usize,
        tally: &mut meter::Tally,
    ) -> Result<()> {
        require_running()?;
        self.require_machine_on()?;
        let names: Vec<_> = plan.recheck.iter().map(|c| c.check.clone()).collect();
        let mut runs = if names.is_empty() {
            vec![]
        } else {
            self.work.run(ctx, tip, &names, true, true)
        };
        tally.ran = count(*ran + runs.len());
        require_running()?;
        if !plan.queued.is_empty() {
            let (_, queued, _) = self.run_families(ctx, tip, &plan.queued, RunPhase::Train)?;
            runs.extend(queued);
            tally.ran = count(*ran + runs.len());
        }
        *ran += runs.len();
        let admitted = || plan.recheck.iter().chain(&plan.queued).copied();
        super::settle::accept(runs, admitted(), verdicts);
        *ran += self.settle_train(ctx, tip, admitted(), verdicts, tally)?;
        tally.ran = count(*ran);
        Ok(())
    }

    /// Whether a build check this round ran has failed, which the round reports on its own.
    fn broke_build(&self, evidence: &Evidence) -> bool {
        evidence
            .failed
            .iter()
            .any(|key| self.round_builds.iter().any(|c| c.key == *key))
    }

    /// Reports the evidence so far under the round's lease, which settles its slice at the hub.
    fn report_slice(&mut self, ctx: &Context, evidence: &Evidence) -> Result<()> {
        let attempt = self.train.as_mut().expect("claimed train");
        let relisted = attempt.relisted;
        attempt.claim.clone().with_lease(ctx, |lease| {
            send(
                ctx,
                Action::Evidence {
                    lease,
                    evidence: evidence.clone(),
                    relisted,
                },
            )
        })?;
        // The hub has replaced the obligations, so later reports of this round only add verdicts.
        attempt.relisted = false;
        Ok(())
    }
}

/// The keys the generation's evidence already holds a verdict for.
pub(super) fn settled_keys(evidence: &Evidence) -> HashSet<ResultKey> {
    evidence
        .passed
        .iter()
        .chain(&evidence.failed)
        .cloned()
        .collect()
}
