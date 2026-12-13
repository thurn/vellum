use super::{Outcome, Reported, RunResult, repair};

/// What a run's Cargo build said when it failed before any check ran (see
/// [`repair::run_failure`]).
pub(super) fn build_failure(
    reported: &[Reported],
    output: &RunResult,
) -> Option<repair::CompileFailure> {
    let ran = reported
        .iter()
        .any(|r| matches!(r.outcome, Outcome::Pass | Outcome::Fail | Outcome::Flaky));
    repair::run_failure(ran, output)
}

/// The two commands of a family, as pass times name them.
pub(in crate::checks) const LIST: &str = "list";
pub(super) const RUN: &str = "run";

/// The cores a check command asks the scheduler for. A `list` command only prints what the
/// family has, so it asks for one core and starts at once; a `run` command asks for the
/// family's `cores`, or else the settings' cores. A gate whose checks are all cached launches neither, so it asks for none.
pub(super) fn cores_for(command: &str, run_cores: u32) -> u32 {
    if command == LIST { 1 } else { run_cores }
}
