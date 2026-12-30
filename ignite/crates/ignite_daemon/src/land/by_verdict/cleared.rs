//! Which checks a pass of the recheck cleared, however the pass ended.

use ignite_core::ids::{CheckName, Commit};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;

use super::super::env::CheckVerdict;
use super::recheck::verdict;

pub(super) enum Checked {
    /// The replay may be pushed: the reply's lines, the exact passes of the held checks, and the
    /// checks that passed on the replay.
    Ready(Vec<(String, String)>, Vec<ResultKey>, Vec<CheckName>),
    /// `staging` moved to this tip. The checks passed on the replay before the pass ended.
    Moved(Commit, Vec<CheckName>),
    /// The pass ended before its recheck did: the landing's turn was over (see [`super::turn`]),
    /// or `staging` moved (see `super::stale`).
    EndedEarly(Ended),
}

impl Checked {
    /// The checks that need no run in a later pass, if they were left to the replay.
    pub(super) fn cleared_mut(&mut self) -> &mut Vec<CheckName> {
        match self {
            Checked::Ready(_, _, cleared) | Checked::Moved(_, cleared) => cleared,
            Checked::EndedEarly(ended) => &mut ended.passed,
        }
    }
}

/// A run in a landing tree that ended its pass.
pub(super) struct Ended {
    pub why: String,
    /// The checks whose own run had finished and passed.
    pub passed: Vec<CheckName>,
}

impl Ended {
    pub(super) fn new(why: String, verdicts: &[CheckVerdict]) -> Ended {
        Ended {
            why,
            passed: passed(verdicts),
        }
    }
}

/// The checks of `verdicts` that ran and passed. A flaky, stopped or deleted one is not among
/// them.
pub(super) fn passed(verdicts: &[CheckVerdict]) -> Vec<CheckName> {
    let passed = verdicts.iter().filter(|v| v.outcome == Outcome::Pass);
    passed.map(|verdict| verdict.check.clone()).collect()
}

/// Whether `check` passed, was flaky, or was left to the replay from an older base and no longer
/// exists on the replay commit (absent from `verdicts`, which only omits checks whose family
/// listed cleanly without them).
pub(super) fn is_cleared(check: &CheckName, left: &[CheckName], verdicts: &[CheckVerdict]) -> bool {
    match verdict(verdicts, check) {
        Some(Outcome::Pass | Outcome::Flaky) => true,
        None => left.contains(check),
        Some(Outcome::Fail | Outcome::Incomplete) => false,
    }
}

/// Whether every one of `checks` passed, was flaky, or was retired from `left` in `verdicts`.
pub(super) fn all_cleared(
    checks: &[CheckName],
    left: &[CheckName],
    verdicts: &[CheckVerdict],
) -> bool {
    checks.iter().all(|check| is_cleared(check, left, verdicts))
}

/// The checks among `checks` that passed, were flaky, or were retired from `left` in `verdicts`.
pub(super) fn cleared_checks(
    checks: &[CheckName],
    left: &[CheckName],
    verdicts: &[CheckVerdict],
) -> Vec<CheckName> {
    checks
        .iter()
        .filter(|check| is_cleared(check, left, verdicts))
        .cloned()
        .collect()
}
