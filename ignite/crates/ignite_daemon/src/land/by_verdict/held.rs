//! The switched-off checks a ticket holds, run by name on the replayed commit of a landing by
//! verdict.
//!
//! The hub may switch such a check on only if it passed on the commit that lands. The gate runs
//! on the ticket's own base, so its pass says nothing of the commits landed since. Such a ticket
//! therefore used to run its whole gate on the newest `staging` commit, again at each new one. On
//! 2026-12-24 two finished changes lost 12 passes that way, 331 minutes, because a commit reached
//! `staging` every few minutes and a gate took 25 to 45. Only the held checks need the exact
//! commit, so only they run there.

use ignite_core::ids::CheckName;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;

use super::super::env::GateTree;
use super::super::env::output::{build_failure_text, failure_text, family_fault};
use super::super::stale::ReadPaths;
use super::Landing;
use super::turn::Turns;
use crate::checks::{CheckRun, RunOptions};
use crate::server::Context;

const NEXT: &str = "test and fix each failed check with the staging changes, or move it to the \
                    ticket that holds the rest of its work with `ignite ticket regression move`, \
                    then run ignite land again";
const NEXT_INCOMPLETE: &str = "run ignite land again. If the replay check remains unresolved, \
                               release with its output";

impl Landing {
    /// Runs the held `checks` in `tree`, listed and keyed as the gate does it, so that one whose
    /// inputs the replay did not change is answered from the gate's own result. Those that passed
    /// on an earlier replay are left out while that pass holds ([`settled`]). What they read is
    /// added to `reads` first, so that a moved `staging` can end them (see [`super::super::stale`]).
    pub(super) fn run_held(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        options: &RunOptions,
        reads: &ReadPaths,
    ) -> CheckRun {
        if checks.is_empty() {
            return CheckRun::default();
        }
        self.gate
            .verify_held(ctx, tree, checks, &[], options, Some(reads))
    }
}

/// The passes of the held `checks` that an earlier replay of this landing still answers, and the
/// checks that have to run on this one.
pub(super) fn settled(turns: &Turns, checks: &[CheckName]) -> (Vec<ResultKey>, Vec<CheckName>) {
    let proven = turns.proven(checks);
    let ran = |check: &&CheckName| !proven.iter().any(|key| key.check == **check);
    let owed = checks.iter().filter(ran).cloned().collect();
    (proven, owed)
}

/// The exact passes of `checks` in `run`.
pub(super) fn passes(checks: &[CheckName], run: &CheckRun) -> Vec<ResultKey> {
    let passed = run.passed_keys.iter();
    passed
        .filter(|key| checks.contains(&key.check))
        .cloned()
        .collect()
}

/// Those of `checks` that `run` did not pass, each with its outcome and why.
pub(super) fn unproven<'a>(
    checks: &'a [CheckName],
    run: &CheckRun,
) -> Vec<(&'a CheckName, Outcome, String)> {
    checks
        .iter()
        .filter(|check| !run.passed_keys.iter().any(|key| key.check == **check))
        .map(|check| {
            let failure = run.failures.iter().find(|failure| failure.check == *check);
            let ran = run.outcomes.iter().find(|(ran, _)| ran == check);
            let outcome = ran.map_or(Outcome::Incomplete, |(_, outcome)| *outcome);
            let why = match failure {
                Some(_) if outcome == Outcome::Incomplete && !run.build_failures.is_empty() => {
                    build_failure_text(run)
                }
                Some(failure) => failure_text(failure),
                None => family_fault(run, check.family())
                    .unwrap_or_else(|| "it did not run and pass there".to_owned()),
            };
            let message = format!(
                "this ticket holds it switched off, and it has to pass on the commit that lands\n\
                 {why}"
            );
            (check, outcome, message)
        })
        .collect()
}

/// What a worker does after a refusal for `unproven`.
pub(super) fn next(unproven: &[(&CheckName, Outcome, String)]) -> &'static str {
    if unproven
        .iter()
        .any(|(_, outcome, _)| *outcome == Outcome::Fail)
    {
        NEXT
    } else {
        NEXT_INCOMPLETE
    }
}
