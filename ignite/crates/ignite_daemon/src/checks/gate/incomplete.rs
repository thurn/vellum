//! What a gate that did not finish left without a verdict, and whether a landing can judge that
//! on its replayed commit instead (see `crate::land::older_base`).

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::IncompleteReason;

use super::GateRun;

/// How many incomplete checks a pass comment names.
const NAMED: usize = 5;

impl GateRun {
    /// Whether the gate did not pass and recorded incomplete checks or incomplete families.
    pub(crate) fn has_incomplete(&self) -> bool {
        let run = &self.run;
        !run.passed()
            && (!run.build_failures.is_empty()
                || !run.listing_build_failures.is_empty()
                || !run.incomplete_families.is_empty()
                || run
                    .outcomes
                    .iter()
                    .any(|(_, outcome)| *outcome == Outcome::Incomplete)
                || run
                    .failures
                    .iter()
                    .any(|failure| failure.outcome == Outcome::Incomplete))
    }

    /// Whether a retry should move off this base before building. A failed listing
    /// has no check to run on a replay. Only a family in scope names a listing
    /// failure here, since a change to the source also records a diagnostic in
    /// `incomplete_families`.
    pub(crate) fn build_or_listing_failed(&self) -> bool {
        let run = &self.run;
        !run.build_failures.is_empty()
            || !run.listing_build_failures.is_empty()
            || run
                .failures
                .iter()
                .any(|f| f.reason == Some(IncompleteReason::BuildFailed))
            || run
                .incomplete_families
                .iter()
                .any(|(name, _)| self.scoped.contains(name))
    }

    /// The checks that could not run because a build they need failed.
    pub(crate) fn unbuilt_checks(&self) -> Vec<CheckName> {
        let failures = self.run.failures.iter();
        failures
            .filter(|failure| failure.reason == Some(IncompleteReason::BuildFailed))
            .map(|failure| failure.check.clone())
            .collect()
    }

    /// The incomplete checks when each could run again alone, on the replayed commit: every
    /// family was listed and every build succeeded. Checks that wait on a failed build are left
    /// out of this, because a gate without them would choose others that need the same build.
    pub(crate) fn incomplete_checks(&self) -> Option<Vec<CheckName>> {
        let run = &self.run;
        let unfinished = || (run.failures.iter()).filter(|f| f.outcome == Outcome::Incomplete);
        let alone = run.incomplete_families.is_empty() && !self.build_or_listing_failed();
        let checks: Vec<CheckName> = unfinished().map(|f| f.check.clone()).collect();
        (alone && !checks.is_empty()).then_some(checks)
    }

    /// What was incomplete and why, for the comment of a pass that this ended: the families that
    /// could not be judged, the failed builds, then the checks, the first [`NAMED`] of them.
    pub(crate) fn incomplete_text(&self) -> String {
        let run = &self.run;
        let families = run.incomplete_families.iter().map(|(why, _)| why.clone());
        let builds = (run.build_failures.iter()).map(|(p, _)| format!("the build of {p} failed"));
        let checks = (run.failures.iter())
            .filter(|f| f.outcome == Outcome::Incomplete)
            .map(
                |f| match f.message.as_deref().and_then(|m| m.lines().next()) {
                    Some(why) => format!("{} ({why})", f.check),
                    None => f.check.to_string(),
                },
            );
        let all: Vec<String> = families.chain(builds).chain(checks).collect();
        let named = all
            .iter()
            .take(NAMED)
            .cloned()
            .collect::<Vec<_>>()
            .join(", ");
        match all.len().saturating_sub(NAMED) {
            0 => named,
            more => format!("{named} and {more} more"),
        }
    }
}
