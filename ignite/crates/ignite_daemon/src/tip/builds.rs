//! The build step of a tip round: the round lists and runs its build checks before listing
//! other families (see "Tip verification" in `docs/ignite.md`).
//!
//! - A build check is a check of a family declared `builds = true` in the check manifests: one
//!   that fails when the code does not compile or type-check. New tickets start at the
//!   `staging` tip, so a tip that does not compile must be found quickly, and not wait behind
//!   the rest of a round, which can take an hour.
//! - The round runs the build checks first, in the `tip` class with the cores set aside for
//!   them (`Reserve::TipBuild`, which the work puts on their commands). When every build check
//!   in the tip's set has a pass, run here or cached, and none waits, the verifier remembers
//!   the tip as built, tells the hub the build is restored, and goes on with the rest of its
//!   checks. The round pushes no ref.
//! - A failing build check ends the build step: the round runs none of its other checks, since
//!   code that does not compile tells them nothing, and the failure is blamed, may be reverted
//!   (`[revert] broken_build`), and holds `master` like any other.

use std::collections::HashMap;

use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::traits::Result;

use super::families::RunPhase;
use super::meter::Tally;
use super::run_plan::RunPlan;
use super::{TipCheck, TipRun, TipVerifier, Unlisted};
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

    /// Whether every build check of `tip` has passed on every platform, with no family still
    /// waiting for a listing. When they have, the verifier remembers `tip` as built, which its
    /// next poll tells the hub, and its platform's canonical verifier reports the build of the
    /// pin restored, which ends an incident about a build check.
    pub(super) fn builds_passed(
        &mut self,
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
                        || (ctx.config.effective_candidate().is_none()
                            && run.outcome == Outcome::Flaky)
                })
            });
        let passed = passed
            && self.check_pin(ctx, tip).is_ok()
            && super::candidate::require_current_policy(ctx).is_ok();
        if !passed {
            return false;
        }
        eprintln!("ignite: the build checks passed at {tip}");
        self.built = Some(tip.clone());
        if ctx.config.revert_first()
            && let Some(platform) = self.canonical_platform(ctx)
            && let Err(error) = self.request(
                ctx,
                ignite_core::tipround::shared::Command::Restored {
                    commit: tip.clone(),
                    platform,
                },
            )
        {
            eprintln!("ignite: could not record the restored build at {tip}: {error}");
        }
        true
    }
}
