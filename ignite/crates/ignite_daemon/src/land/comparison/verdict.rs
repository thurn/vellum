//! Converting between a comparison in a landing tree and the verdict the hub shares.

use ignite_core::ids::Commit;
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{ComparedCheck, ComparisonRun};

use super::{CheckVerdict, Context};

/// The verdict `run` gives at `onto`: it was made there, or nothing the check reads differs
/// between the two commits. Most of a check's inputs are directories, such as a crate's, so a
/// changed file inside one counts. When only a changed file with an input's own path did, a
/// landing on 2026-12-24 reported a verdict 26 commits old, with the input hash of the old
/// commit, and the hub took it for a different failure from another landing's at the tip.
pub(super) fn verdict_at(
    ctx: &Context,
    run: &ComparisonRun,
    onto: &Commit,
) -> Option<CheckVerdict> {
    let verdict = run.verdict.clone()?;
    if run.commit != *onto {
        let moved = ChangedPaths::new(&ctx.git.changed(&run.commit, onto).ok()?);
        if verdict.inputs.is_empty() || verdict.inputs.iter().any(|path| moved.holds_within(path)) {
            return None;
        }
    }
    Some(from_shared(verdict))
}

pub(super) fn from_shared(verdict: ComparedCheck) -> CheckVerdict {
    CheckVerdict {
        check: verdict.check,
        outcome: verdict.outcome,
        absent: false,
        failed_key: verdict.failed_key,
        platform: verdict.platform,
        inputs: verdict.inputs,
        comparison_patterns: None,
        output: verdict.output,
        build_failed: false,
        compile_errors: std::collections::BTreeSet::new(),
        seen_at: None,
        took_ms: 0,
    }
}

/// `verdict` as other landings may read it, when it is conclusive.
pub(super) fn shared(verdict: &CheckVerdict) -> Option<ComparedCheck> {
    if verdict.build_failed || verdict.seen_at.is_some() {
        return None;
    }
    let outcome = match verdict.outcome {
        Outcome::Pass | Outcome::Flaky => Outcome::Pass,
        Outcome::Fail
            if verdict.failed_key.as_ref().is_some_and(|key| {
                key.check == verdict.check && key.platform == verdict.platform
            }) =>
        {
            Outcome::Fail
        }
        Outcome::Fail | Outcome::Incomplete => return None,
    };
    Some(ComparedCheck {
        express: None,
        check: verdict.check.clone(),
        outcome,
        failed_key: verdict.failed_key.clone(),
        platform: verdict.platform,
        inputs: verdict.inputs.clone(),
        output: verdict.output.clone(),
    })
}
