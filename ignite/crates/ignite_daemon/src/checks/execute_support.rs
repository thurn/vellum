use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ignite_core::protocol::Class;
use ignite_core::protocol::hub::RunStage;

use crate::checks::{CheckSettings, Listed};

use super::{Adapter, Family, Keyed, Outcome, Reported, RunOptions, RunResult, repair, supervise};

/// A verb process can read the result before the daemon tells it the verb was stopped.
/// The supervisor marks the run before sending SIGTERM, which nextest can report as failure.
pub(in crate::checks) fn interrupted(output: &RunResult) -> bool {
    crate::steps::stop_requested()
        || (output.exit != Some(0) && supervise::ResultFile::ended_from_outside(&output.output))
}

/// How [`super::Checks::execute`] interacts with a caller's stop flag.
#[derive(Clone, Copy)]
pub(crate) struct Stop<'a> {
    flag: &'a AtomicBool,
    /// Whether a confirmed failure in this run raises `flag` and emits the gate's first-failure
    /// notice. Landing gates set this so peer families stop; tip batches leave it false so a
    /// failure in one batch does not abort the family's remaining batches.
    on_failure: bool,
}

impl<'a> Stop<'a> {
    pub(crate) fn fail_fast(flag: &'a AtomicBool) -> Self {
        Self {
            flag,
            on_failure: true,
        }
    }

    pub(crate) fn external(flag: &'a AtomicBool) -> Self {
        Self {
            flag,
            on_failure: false,
        }
    }

    pub(super) fn fail_flag(self) -> Option<&'a AtomicBool> {
        self.on_failure.then_some(self.flag)
    }
}

/// Whether the verb was stopped or the caller's stop flag has been raised.
pub(in crate::checks) fn stopped(stop: Option<Stop<'_>>) -> bool {
    crate::steps::stop_requested() || stop.is_some_and(|stop| stop.flag.load(Ordering::SeqCst))
}

/// The variable that tells each check command its class, so a family can wait longer for a slow
/// tool outside the landing gate.
pub(super) const CLASS_ENV: &str = "IGNITE_CLASS";

/// The class a check command is told. A scheduled sweep verifies `master` as a tip round does,
/// so its commands are told `tip` although the sweep is planned as idle work. The count gate
/// stores a count and files its trend's tickets only for a verified commit, and while it was
/// told `idle` it dropped every sweep's count.
pub(super) fn told_class(options: &RunOptions) -> Class {
    if matches!(options.stage, RunStage::TipBefore | RunStage::TipAfter) {
        Class::Tip
    } else {
        options.class
    }
}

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

/// Most listings only print check names. A family that prepares checks in parallel
/// can request more cores for `list` independently of its `run` request. A cargo-nextest listing
/// first compiles whatever is out of date, so it asks for `settings.nextest_list_cores`. A run
/// that `grows` asks for `settings.growing_cores`.
pub(super) fn cores_for(command: &str, family: &Family, settings: &CheckSettings) -> u32 {
    if command == LIST {
        family.list_cores.unwrap_or(match family.adapter {
            Adapter::Nextest => settings.nextest_list_cores,
            Adapter::Jsonl => 1,
        })
    } else {
        family.cores.unwrap_or(if family.grows {
            settings.growing_cores
        } else {
            settings.cores
        })
    }
}

/// How many tests of one `ignite test` command may reach the test runner's time limit before the
/// command ends. More than one test can be slow on its own, but several usually share a cause.
const TEST_TIMEOUTS: u32 = 4;

/// The setting that ends an `ignite test` run at [`TEST_TIMEOUTS`]. Every other verb needs a
/// verdict on each test, however long the run takes.
pub(super) fn timeout_env(options: &RunOptions) -> Option<(String, String)> {
    (options.verb == "test").then(|| {
        let name = supervise::STOP_AFTER_TIMEOUTS.to_owned();
        (name, TEST_TIMEOUTS.to_string())
    })
}

/// What a cargo-nextest run reported. When Ignite ended the command itself, a test that the
/// signal stopped did not fail, so it counts as not reported.
pub(super) fn nextest_reported(output: &RunResult, checks: &[Keyed]) -> Vec<Reported> {
    let listed: Vec<Arc<Listed>> = checks.iter().map(|k| k.listed.clone()).collect();
    let text = std::fs::read_to_string(&output.output).unwrap_or_default();
    let mut reported = super::adapters::nextest_results(&text, &listed);
    reported.retain(|r| !(output.hung && r.interrupted));
    reported
}

/// What an incomplete check's report says, or why its command ended before the check did.
pub(super) fn said(report: Option<&Reported>, output: &RunResult) -> Option<String> {
    let stopped = || supervise::stopped_by_timeouts(&output.output).filter(|_| output.hung);
    report
        .and_then(|r| r.message.clone())
        .or_else(stopped)
        .or_else(|| supervise::out_of_memory(&output.output))
}
