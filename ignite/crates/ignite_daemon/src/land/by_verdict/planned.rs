//! What a landing by verdict runs again on its replayed commit.

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::traits::Rebase;

use super::super::both_sides::Sides;
use super::super::env::CheckVerdict;
use super::super::replies::{conflict, nothing_to_land, stopped};
use super::super::watch::{Replay, Settled};
use super::{Landing, Rebased, Stop, short};
use crate::server::{Context, error_reply};
use crate::steps;

/// What a replay runs again before it is pushed.
pub(super) struct Recheck<'a> {
    pub source: &'a std::sync::Arc<Replay>,
    pub repairs: &'a [CheckName],
    /// `recheck_on_overlap`, when the ticket and the commits since its gated base change a
    /// common path, and the checks the gate left to the replay because they fail at its base.
    pub checks: &'a [CheckName],
    /// The subset of `checks` the gate left to the replay because they failed or were incomplete
    /// at its older base. One absent from a clean listing on the replay was removed on `staging`
    /// and is cleared rather than treated as incomplete.
    pub left: &'a [CheckName],
    /// The families declared `builds = true` that the gate judged, when commits have landed
    /// since its base (`recheck_builds`). The gate compiled the change only on its base, so
    /// these say whether it still compiles with what landed since.
    pub families: &'a [String],
    /// The build families of the whole replay, used to choose a warm checkout even when
    /// the overlapping source checks run first.
    pub tree_families: &'a [String],
    /// What the change and the commits landed since its gated base edit. Of `families`, only
    /// the checks whose inputs both touch run (see [`crate::land::both_sides`]).
    pub sides: &'a Sides,
    /// The checks this pass already found failing on the `staging` commit under the replay, so
    /// that their result on the replay decides nothing (see [`Landing::judge_on_staging`]).
    pub known: &'a [CheckName],
    /// The switched-off checks that the ticket holds and the gate passed, when the replay is onto
    /// another commit than the gate's base. Each has to pass on the replayed commit (see
    /// [`super::held`]).
    pub held: &'a [CheckName],
    /// The files whose conflicts the replay resolved (`[land.merge_additions]`). The checks of
    /// its `lint` families among `families` then all have to pass, and the landing is refused
    /// with the conflict in these files when they do not.
    pub merged: Option<&'a [String]>,
    /// The base of the gate, which did not fail these checks or found them failing there.
    pub gated_on: &'a Commit,
}

impl Recheck<'_> {
    pub(super) fn is_empty(&self) -> bool {
        self.held.is_empty() && self.judges_nothing()
    }

    /// Whether a pass of every check it runs counts wherever `staging` is by then.
    ///
    /// The gate left these checks to the replay because it could not judge them at its older base.
    /// The landing drops each one that passes on any replay, so a commit that lands meanwhile
    /// sends none of them back. A check of `overlap` (`recheck_on_overlap`), a repair, a held
    /// check and a build family are all judged on the commit that is pushed.
    pub(super) fn counts_on_any_tip(&self, overlap: &[CheckName]) -> bool {
        !self.checks.is_empty()
            && self.families.is_empty()
            && self.held.is_empty()
            && self.repairs.is_empty()
            && self
                .checks
                .iter()
                .all(|check| self.left.contains(check) && !overlap.contains(check))
    }

    /// Whether only the held checks run.
    pub(super) fn judges_nothing(&self) -> bool {
        self.checks.is_empty() && self.families.is_empty()
    }

    /// The reply that refuses a replay of merged text which `verdicts` do not show to pass lint:
    /// the conflict, as if it had not been resolved. A check that did not run proves nothing,
    /// and one that fails on `staging` too may hide a fault of the merge, so neither passes.
    pub(super) fn unlinted(
        &self,
        ctx: &Context,
        onto: &Commit,
        verdicts: &[CheckVerdict],
    ) -> Option<Stop> {
        let files = self.merged?;
        let rule = ctx.config.land.merge_additions.as_ref()?;
        let passed = rule.lint.iter().all(|family| {
            let mut ran = verdicts
                .iter()
                .filter(|v| v.check.family() == family)
                .peekable();
            !self.known.iter().any(|check| check.family() == family)
                && ran.peek().is_some()
                && ran.all(|v| matches!(v.outcome, Outcome::Pass | Outcome::Flaky))
        });
        (!passed).then(|| conflict(ctx, onto, files))
    }

    /// Whether this recheck runs `check`, either by name or as part of a build family.
    pub(super) fn covers(&self, check: &CheckName) -> bool {
        self.checks.contains(check) || self.families.iter().any(|family| family == check.family())
    }

    /// The configured checks, then every check of the families that the replay gave a verdict.
    pub(super) fn judged(&self, replay: &[CheckVerdict]) -> Vec<CheckName> {
        let mut checks = self.checks.to_vec();
        for result in replay {
            if self.families.iter().any(|f| f == result.check.family())
                && !checks.contains(&result.check)
                && !self.known.contains(&result.check)
            {
                checks.push(result.check.clone());
            }
        }
        checks
    }

    /// The configured checks, then each family as `<family>:*`, for a replay that could not run.
    pub(super) fn planned(&self) -> Vec<CheckName> {
        let families = self
            .families
            .iter()
            .filter_map(|family| CheckName::new(format!("{family}:*")).ok());
        let named = self.held.iter().chain(self.checks);
        named.cloned().chain(families).collect()
    }

    /// What the replay ran, for the `recheck` line: the configured checks by name and, of each
    /// family, the checks both sides touch.
    pub(super) fn describe(&self) -> String {
        self.held
            .iter()
            .chain(self.checks.iter().filter(|c| !self.held.contains(c)))
            .map(|check| check.as_str().to_owned())
            .chain(
                self.families
                    .iter()
                    .map(|family| format!("the {family} checks the change and staging both touch")),
            )
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Replays in Git's object database without changing the ticket tree.
///
/// `tip` was read some time ago, so a conflict with it is judged again on the newest tip (see
/// [`Landing::confirmed`]). When that tip has no conflict, the replay is onto it: the caller goes
/// on from the result's `onto`, not from `tip`.
pub(super) fn replay_candidate(
    landing: &Landing,
    ctx: &Context,
    source: &Replay,
    tip: &Commit,
) -> Result<Rebased, Stop> {
    let staging = &ctx.config.repository.staging;
    steps::step(format!("rebasing onto {staging} {} in git", short(tip)));
    let replay = source
        .onto(ctx, tip)
        .map_err(|error| Box::new(error_reply(&error)))?;
    if steps::stop_requested() {
        return Err(stopped());
    }
    match replay {
        Rebase::Clean { onto, head, .. } if head == onto => Err(nothing_to_land(staging)),
        Rebase::Clean {
            onto,
            head,
            landed_since,
        } => Ok(Rebased {
            onto,
            head,
            landed_since,
        }),
        Rebase::Conflict { files } => {
            let tip = tip.clone();
            let newest = landing.confirmed(ctx, source, Settled::Conflicts { tip, files })?;
            Landing::refuse_if_policy_changed(ctx)?;
            replay_candidate(landing, ctx, source, &newest)
        }
    }
}
