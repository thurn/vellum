//! Read CPU time at the supervisor boundary. Joining a current product costs no build
//! seconds. The build manager pays its measured usage to one caller only.

use crate::server::Context;
use ignite_core::explore::Assignment;
use ignite_core::ids::TreeId;
use ignite_core::traits::{
    BuildFor, BuildResult, Builds, CommandSpec, Launcher, Reserve, RunResult,
};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// Why a batch has no result when the allowance left no time for its first `next`. It ends a
/// nightly run successfully.
pub(super) const ALLOWANCE_SPENT: &str = "allowance spent";

/// A command killed at a time limit shorter than this was cut by the allowance. One killed
/// after a longer limit hung.
const CUT_BELOW_S: u64 = 60;

#[derive(Default)]
struct Spent {
    build_s: f64,
    run_s: f64,
}

pub(super) struct Meter {
    launcher: Arc<dyn Launcher>,
    builds: Arc<dyn Builds>,
    spent: Mutex<Spent>,
    limit: Option<u32>,
    expires: Option<ignite_core::time::Timestamp>,
    clock: Arc<dyn ignite_core::traits::Clock>,
    parallel: AtomicU32,
    /// Whether the allowance or the night's expiry refused or cut the last command.
    cut: AtomicBool,
    /// The machine is a cloud container on a nightly exploration, which runs nothing else, so
    /// one build or command may hold every core.
    pub(super) whole: bool,
}

pub(super) fn measure(ctx: &Context, job: &Assignment, parallel: u32) -> (Context, Arc<Meter>) {
    let meter = Arc::new(Meter {
        launcher: ctx.launcher.clone(),
        builds: ctx.builds.clone(),
        spent: Mutex::default(),
        limit: job.max_cpu_s,
        clock: ctx.clock.clone(),
        expires: job.expires,
        parallel: AtomicU32::new(parallel.max(1)),
        cut: AtomicBool::new(false),
        whole: job.max_cpu_s.is_some()
            && job.matrix.is_none()
            && ctx
                .machine
                .as_str()
                .starts_with(ignite_core::config::CLOUD_MACHINE_PREFIX),
    });
    let mut measured = ctx.clone();
    measured.launcher = meter.clone();
    measured.builds = meter.clone();
    (measured, meter)
}

impl Meter {
    fn charge_build(&self, seconds: f64) {
        self.spent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .build_s += seconds.max(0.);
    }

    fn charge_run(&self, seconds: f64) {
        self.spent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .run_s += seconds.max(0.);
    }

    fn run_seconds(&self) -> f64 {
        self.spent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .run_s
    }

    pub(super) fn set_parallel(&self, workers: u32) {
        self.parallel.store(workers.max(1), Ordering::Relaxed);
    }

    /// Runs a product's build command as a batch's own commands would run it, bounded only by
    /// the night's expiry and charged as build time, like a product build.
    pub(super) fn build(&self, spec: &CommandSpec) -> RunResult {
        let mut spec = spec.clone();
        let until = self.expires.map(|at| at.seconds_since(self.clock.now()));
        if until.is_some_and(|s| s < 1.) {
            return RunResult {
                exit: None,
                output: std::path::PathBuf::new(),
                usage: ignite_core::protocol::Usage::default(),
                hung: false,
            };
        }
        spec.hang_limit_s = until.map(|s| s.floor() as u64);
        spec.class = ignite_core::protocol::Class::Batch;
        if self.whole {
            spec.reserve = Some(Reserve::Container);
            spec.cores = Reserve::EVERY_CORE;
        }
        let run = self.launcher.run(&spec);
        self.charge_build(run.usage.cpu_s);
        run
    }

    pub(super) fn seconds(&self) -> f64 {
        let spent = self.spent.lock().unwrap_or_else(PoisonError::into_inner);
        spent.build_s + spent.run_s
    }

    /// The CPU seconds of the allowance that the batch's commands have not used; without end when
    /// the job has no allowance.
    pub(super) fn left(&self) -> f64 {
        self.limit.map_or(f64::INFINITY, |limit| {
            (f64::from(limit) - self.run_seconds()).max(0.)
        })
    }

    /// Whether the allowance or the night's expiry refused the last command, or gave it so
    /// little time that it was killed.
    pub(super) fn cut_short(&self) -> bool {
        self.cut.load(Ordering::Relaxed)
    }

    pub(super) fn expired(&self) -> bool {
        self.expires
            .is_some_and(|at| at.seconds_since(self.clock.now()) < 1.)
    }
}

impl Launcher for Meter {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let mut spec = spec.clone();
        let mut short = false;
        if let Some(limit) = self.limit {
            // A cold product build happens once for the night and can exceed one batch's
            // 1800 CPU-second cap; bound commands against the command share so the batch
            // still runs checks and records a result, while `seconds()` still reports both.
            let left = f64::from(limit) - self.run_seconds();
            let until = self
                .expires
                .map_or(0., |at| at.seconds_since(self.clock.now()));
            if left < 1. || until < 1. {
                self.cut.store(true, Ordering::Relaxed);
                return RunResult {
                    exit: None,
                    output: std::path::PathBuf::new(),
                    usage: ignite_core::protocol::Usage::default(),
                    hung: false,
                };
            }
            let parallel = self.parallel.load(Ordering::Relaxed);
            let denom = f64::from(parallel.max(spec.cores).max(1));
            let seconds = ((left / denom).floor() as u64)
                .max(1)
                .min(until.floor() as u64);
            short = seconds < CUT_BELOW_S && spec.hang_limit_s.is_none_or(|own| own >= seconds);
            spec.hang_limit_s = Some(spec.hang_limit_s.unwrap_or(seconds).min(seconds));
            spec.class = ignite_core::protocol::Class::Batch;
            if self.whole {
                spec.reserve = Some(Reserve::Container);
            }
        } else {
            spec.reserve = Some(Reserve::Audit);
            spec.cores = 1;
        }
        let run = self.launcher.run(&spec);
        self.charge_run(run.usage.cpu_s);
        self.cut.store(short && run.hung, Ordering::Relaxed);
        run
    }
}

impl Builds for Meter {
    fn ensure(&self, tree: &TreeId, product: &str, packages: &[String]) -> BuildResult {
        self.builds.ensure(tree, product, packages)
    }

    fn selected(&self, tree: &TreeId, product: &str, packages: &[String]) -> Vec<String> {
        self.builds.selected(tree, product, packages)
    }

    fn ensure_for(
        &self,
        tree: &TreeId,
        product: &str,
        packages: &[String],
        who: &BuildFor,
    ) -> BuildResult {
        // Products are built once per night; stop only if the night has expired so a cold
        // release build exceeding one batch's cap does not fail the remaining products.
        if self.expires.is_some_and(|at| at <= self.clock.now()) {
            return BuildResult::Failed {
                output: std::path::PathBuf::new(),
                usage: ignite_core::protocol::Usage::default(),
            };
        }
        // An audit's builds take one core. On 2026-12-22 a container compiled `fuzz-tests` that
        // way for 30 minutes while its other cores had nothing to do.
        let mut who = who.clone();
        if self.whole {
            who.reserve = Some(Reserve::Container);
        }
        let built = self.builds.ensure_for(tree, product, packages, &who);
        if let BuildResult::Built { usage, .. } | BuildResult::Failed { usage, .. } = &built {
            self.charge_build(usage.cpu_s);
        }
        built
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::idle::tests::Fixture;
    use ignite_core::explore::Lane;
    use ignite_core::ids::{Commit, TicketId};
    use ignite_core::protocol::{Class, Usage};
    use ignite_core::traits::Clock;
    use std::path::PathBuf;

    struct RecordingLauncher {
        seen: Mutex<Vec<CommandSpec>>,
        cpu_s: f64,
    }

    impl Launcher for RecordingLauncher {
        fn run(&self, spec: &CommandSpec) -> RunResult {
            self.seen.lock().unwrap().push(spec.clone());
            RunResult {
                exit: Some(0),
                output: PathBuf::new(),
                usage: Usage {
                    cpu_s: self.cpu_s,
                    ..Usage::default()
                },
                hung: false,
            }
        }
    }

    fn nightly_job(limit: u32, expires: ignite_core::time::Timestamp) -> Assignment {
        Assignment {
            id: 1,
            commit: Commit::new("0123456789abcdef0123456789abcdef01234567").unwrap(),
            lane: Lane::Differential,
            family: "seeds".into(),
            omitted: None,
            ticket: Some(TicketId::new("T1").unwrap()),
            max_cpu_s: Some(limit),
            expires: Some(expires),
            matrix: None,
        }
    }

    fn cmd(cores: u32) -> CommandSpec {
        CommandSpec {
            args: vec!["run".into()],
            cwd: PathBuf::from("."),
            env: Vec::new(),
            class: Class::Idle,
            cores,
            resources: Vec::new(),
            grows: false,
            tree: None,
            ticket: None,
            hang_limit_s: None,
            reserve: None,
        }
    }

    #[test]
    fn small_positive_allowance_gets_one_second_until_spent() {
        let f = Fixture::new();
        let launcher = Arc::new(RecordingLauncher {
            seen: Mutex::default(),
            cpu_s: 2.0,
        });
        let mut ctx = f.ctx.clone();
        ctx.launcher = launcher.clone();

        let job = nightly_job(2, f.clock.now().plus_seconds(3600.0));
        let (measured, _) = measure(&ctx, &job, 4);
        assert_eq!(measured.launcher.run(&cmd(1)).exit, Some(0));
        assert_eq!(launcher.seen.lock().unwrap()[0].hang_limit_s, Some(1));
        assert_eq!(measured.launcher.run(&cmd(1)).exit, None);
    }
}
