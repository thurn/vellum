use std::sync::atomic::{AtomicBool, Ordering};

use super::{Outcome, Reported, RunResult, repair, supervise};

/// A verb process can read the result before the daemon tells it the verb was stopped.
/// The supervisor marks the run before sending SIGTERM, which nextest can report as failure.
pub(in crate::checks) fn interrupted(output: &RunResult) -> bool {
    crate::steps::stop_requested()
        || (output.exit != Some(0) && supervise::ResultFile::ended_from_outside(&output.output))
}

/// Whether the verb was stopped or the landing gate found a confirmed failure.
pub(super) fn stopped(stop: Option<&AtomicBool>) -> bool {
    crate::steps::stop_requested() || stop.is_some_and(|stop| stop.load(Ordering::SeqCst))
}

/// The variable that tells each check command its class, so a family can wait longer for a slow
/// tool outside the landing gate.
pub(super) const CLASS_ENV: &str = "IGNITE_CLASS";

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
