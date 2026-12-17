//! The green branch: a round lists and runs its build checks before listing other families, and moves
//! `repository.green` to the tip once they have all passed (see "Tip verification" in
//! `docs/ignite.md`).
//!
//! - A build check is a check of a family declared `builds = true` in the check manifests: one
//!   that fails when the code does not compile or type-check. Agents start work from `green`, so
//!   it must only hold commits that compile, and it must not wait behind the rest of a round,
//!   which can take an hour.
//! - The round runs the build checks first, in the `tip` class with the cores set aside for
//!   them (`Reserve::TipBuild`, which the work puts on their commands). When every build check
//!   in the tip's set has a pass, run here or cached, and none waits, the round pushes the tip
//!   to `green` and goes on with the rest of its checks. Whatever they find, `green` stays.
//! - A failing build check ends the build step: the round runs none of its other checks, since
//!   code that does not compile tells them nothing, and the failure is blamed and holds
//!   `master` like any other.
//! - With `repository.green` unset there is no build step, and a round does what it did before
//!   the green branch existed.
//!
//! In train mode a round verifies a train's head, not the `staging` tip, so the build step
//! above never runs on `staging`. On December 16 train 4 was stuck, and `green` stayed for nine
//! hours at the `master` train 3 had shipped, so new tickets started without any of the
//! landings since. A canonical verifier that no train needs (its platform has passed the
//! generation, a repair is being written, or no train is active) therefore runs a round for
//! `green` alone, after the train's portable batches and before the sweep of deferred checks:
//!
//! - Its target is the newest `staging` tip, when `green` is an ancestor of it and not already
//!   there, and this verifier has not run such a round at that tip before. `green` never moves
//!   backward, and `master` still moves only when a train promotes.
//! - It lists the build families as the build step does, runs this platform's build checks with
//!   no cached result in [`RunPhase::Green`], and fills the other platforms' from the cache.
//!   When every listed build check has a pass and no family waits for a peer's listing, it
//!   moves `green` to the tip. Each platform's canonical verifier runs the same round, so the
//!   last one to finish sees the others' passes and moves `green`.
//! - A failure is reported nowhere and leaves `green` where it was: the train that cuts the
//!   tip runs the same checks and blames the failure. The round yields between batches once a
//!   train needs this platform.

use std::collections::HashMap;

use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::traits::{Push, Result};

use super::candidate::Selected;
use super::families::RunPhase;
use super::meter::{self, Tally};
use super::round::require_running;
use super::run_plan::RunPlan;
use super::verify::count;
use super::{ListingPhase, TipCheck, TipOutcome, TipRun, TipVerifier, Unlisted};
use crate::server::Context;

impl TipVerifier {
    /// Runs the first phase without waiting for any other family's listing or budget.
    pub(super) fn run_build(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        checks: &[TipCheck],
        plan: &RunPlan<'_>,
        verdicts: &mut HashMap<ResultKey, TipRun>,
        tally: &mut Tally,
    ) -> Result<Option<Commit>> {
        if !plan.queued.is_empty() {
            let (superseded, runs, elsewhere) =
                self.run_families(ctx, tip, &plan.queued, RunPhase::Build)?;
            super::split::note_elsewhere(tally, &elsewhere);
            self.record_runs(checks, runs, verdicts, tally);
            if superseded.is_some() {
                return Ok(superseded);
            }
        }
        self.run_rechecks(ctx, tip, checks, &plan.recheck, verdicts, tally);
        Ok(None)
    }
}

impl TipVerifier {
    /// In train mode, a round for `green` at the newest `staging` tip when one is due, and
    /// otherwise the sweep of the deferred checks at `master` when that is due.
    pub(super) fn green_or_sweep(&self, ctx: &Context, master: &Commit) -> Option<Selected> {
        self.green_target(ctx)
            .or_else(|| self.sweep_target(ctx, master))
    }

    /// The newest `staging` tip, when `green` is a strict ancestor of it and this verifier has
    /// not yet run a round for `green` there. A `green` that cannot be read selects nothing.
    fn green_target(&self, ctx: &Context) -> Option<Selected> {
        let branch = ctx.config.repository.green.as_ref()?;
        let staging = ctx.git.tip(&ctx.config.repository.staging).ok()?;
        if self.greened.as_ref() == Some(&staging) {
            return None;
        }
        let at = ctx.git.tip(branch).ok()?;
        if at == staging || !ctx.git.is_ancestor(&at, &staging).unwrap_or(false) {
            return None;
        }
        Some(Selected {
            commit: staging,
            descendant: None,
            pin: None,
            recovery: None,
            portable: false,
            green: true,
        })
    }

    /// A round for `green` at `tip`, metered so the time and cores it used are counted.
    pub(super) fn metered_green(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        tally: &mut Tally,
    ) -> Result<TipOutcome> {
        // Drops any wait for a tree left over from before the round.
        self.work.take_tree_wait_s();
        let (meter, metered) = meter::Meter::start(ctx, self.clocks.clone());
        let outcome = self.green_round(&metered, tip, tally);
        self.save(ctx);
        let budgets = self.work.family_budgets();
        meter.waited_for_tree(self.work.take_tree_wait_s());
        meter::send(ctx, &meter.finish(ctx, tip, tally, &budgets));
        outcome
    }

    /// Runs the build checks at `tip` and moves `green` there once every one has passed on
    /// every platform (see the module documentation).
    fn green_round(
        &mut self,
        ctx: &Context,
        tip: &Commit,
        tally: &mut Tally,
    ) -> Result<TipOutcome> {
        crate::steps::step(format!(
            "running the build checks at staging {tip} for green"
        ));
        self.listed.clear();
        self.own_outputs.clear();
        let mut builds = self.candidate_checks(ctx, tip, ListingPhase::Build)?;
        require_running()?;
        builds.checks = super::train::distinct_keys(std::mem::take(&mut builds.checks));
        self.record_listing(&builds);
        if let Some(by) = self.yield_to_train(ctx, "the build checks for green", tip) {
            return Ok(TipOutcome::Superseded { by });
        }
        let mut verdicts = HashMap::new();
        Self::fill_from_cache(
            ctx,
            builds.checks.iter().filter(|check| check.runnable),
            &mut verdicts,
        )?;
        tally.cached = count(verdicts.len());
        let pending: Vec<&TipCheck> = builds
            .checks
            .iter()
            .filter(|check| check.runnable && !verdicts.contains_key(&check.key))
            .collect();
        if !pending.is_empty() {
            let (ended, runs, _) = self.run_families(ctx, tip, &pending, RunPhase::Green)?;
            let checks = builds.checks.clone();
            self.record_runs(&checks, runs, &mut verdicts, tally);
            if let Some(by) = ended {
                eprintln!("ignite: the build checks at {tip} for green yielded to {by}");
                return Ok(TipOutcome::Superseded { by });
            }
        }
        require_running()?;
        let peers = self.candidate_checks(ctx, tip, ListingPhase::PeerBuild)?;
        builds.append(peers);
        builds.checks = super::train::distinct_keys(std::mem::take(&mut builds.checks));
        Self::fill_from_cache(ctx, &builds.checks, &mut verdicts)?;
        let passed = !builds.checks.is_empty()
            && builds.unlisted.is_empty()
            && builds.checks.iter().all(|check| {
                verdicts
                    .get(&check.key)
                    .is_some_and(|run| run.outcome == Outcome::Pass)
            });
        if passed {
            move_green(ctx, tip);
        }
        self.greened = Some(tip.clone());
        Ok(TipOutcome::BuildsChecked {
            moved: passed && green_holds(ctx, tip),
        })
    }
}

/// Whether `repository.green` is at `tip` or past it.
fn green_holds(ctx: &Context, tip: &Commit) -> bool {
    ctx.config.repository.green.as_ref().is_some_and(|green| {
        ctx.git
            .tip(green)
            .and_then(|at| ctx.git.is_ancestor(tip, &at))
            .unwrap_or(false)
    })
}

/// Attempts to publish green once the build phase has accounted for its required listings
/// and the checks of each applicable platform have passed for their listed inputs.
pub(super) fn advance_if_ready(
    verifier: &TipVerifier,
    ctx: &Context,
    tip: &Commit,
    checks: &[TipCheck],
    unlisted: &[Unlisted],
    verdicts: &HashMap<ResultKey, TipRun>,
) -> bool {
    let passed = !checks.is_empty()
        && unlisted.is_empty()
        && checks.iter().all(|check| {
            verdicts.get(&check.key).is_some_and(|run| {
                run.outcome == Outcome::Pass
                    || (ctx.config.effective_candidate().is_none() && run.outcome == Outcome::Flaky)
            })
        });
    let passed = passed
        && verifier.check_pin(ctx, tip).is_ok()
        && super::candidate::require_current_policy(ctx).is_ok();
    if passed {
        move_green(ctx, tip);
        if ctx.config.revert_first()
            && let Some(platform) = verifier.canonical_platform(ctx)
            && let Some(branch) = &ctx.config.repository.green
            && ctx.git.tip(branch).is_ok_and(|actual| actual == *tip)
            && let Err(error) = verifier.request(
                ctx,
                ignite_core::tipround::shared::Command::Restored {
                    commit: tip.clone(),
                    platform,
                },
            )
        {
            eprintln!("ignite: could not record the restored green at {tip}: {error}");
        }
    }
    passed
}

/// Pushes `tip` to `repository.green`. A refused push is fine when `green` already holds the
/// tip, as when another machine's round moved it there or past it first; otherwise it is
/// logged and `green` stays where it is until a later round moves it. Nothing here holds
/// `master` or ends the round.
pub(crate) fn move_green(ctx: &Context, tip: &Commit) {
    let Some(green) = &ctx.config.repository.green else {
        return;
    };
    match ctx.git.push(&ctx.repo, tip, green) {
        Ok(Push::Pushed { .. }) => {
            eprintln!("ignite: the build checks passed; {green} is at {tip}");
        }
        Ok(Push::Rejected { reason }) => {
            if !green_holds(ctx, tip) {
                eprintln!("ignite: {green} did not move to {tip}: {reason}");
            }
        }
        Err(error) => eprintln!("ignite: {green} did not move to {tip}: {error}"),
    }
}
