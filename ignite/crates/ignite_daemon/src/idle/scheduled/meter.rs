//! Read CPU time at the supervisor boundary. Joining a current product costs no build
//! seconds. The build manager pays its measured usage to one caller only.

use crate::server::Context;
use ignite_core::explore::Assignment;
use ignite_core::ids::TreeId;
use ignite_core::traits::{
    BuildFor, BuildResult, Builds, CommandSpec, Launcher, Reserve, RunResult,
};
use std::sync::{Arc, Mutex, PoisonError};

pub(super) struct Meter {
    launcher: Arc<dyn Launcher>,
    builds: Arc<dyn Builds>,
    cpu_s: Mutex<f64>,
    limit: Option<u32>,
    expires: Option<ignite_core::time::Timestamp>,
    clock: Arc<dyn ignite_core::traits::Clock>,
    parallel: u32,
}

pub(super) fn measure(ctx: &Context, job: &Assignment, parallel: u32) -> (Context, Arc<Meter>) {
    let meter = Arc::new(Meter {
        launcher: ctx.launcher.clone(),
        builds: ctx.builds.clone(),
        cpu_s: Mutex::default(),
        limit: job.max_cpu_s,
        clock: ctx.clock.clone(),
        expires: job.expires,
        parallel,
    });
    let mut measured = ctx.clone();
    measured.launcher = meter.clone();
    measured.builds = meter.clone();
    (measured, meter)
}

impl Meter {
    fn charge(&self, seconds: f64) {
        *self.cpu_s.lock().unwrap_or_else(PoisonError::into_inner) += seconds.max(0.);
    }

    pub(super) fn seconds(&self) -> f64 {
        *self.cpu_s.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Launcher for Meter {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let mut spec = spec.clone();
        if let Some(limit) = self.limit {
            let left = f64::from(limit) - self.seconds();
            let until = self
                .expires
                .map_or(0., |at| at.seconds_since(self.clock.now()));
            let seconds = (left / f64::from(self.parallel.max(spec.cores)))
                .min(until)
                .floor() as u64;
            if seconds == 0 {
                return RunResult {
                    exit: None,
                    output: std::path::PathBuf::new(),
                    usage: ignite_core::protocol::Usage::default(),
                    hung: false,
                };
            }
            spec.hang_limit_s = Some(spec.hang_limit_s.unwrap_or(seconds).min(seconds));
            spec.class = ignite_core::protocol::Class::Batch;
        } else {
            spec.reserve = Some(Reserve::Audit);
            spec.cores = 1;
        }
        let run = self.launcher.run(&spec);
        self.charge(run.usage.cpu_s);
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
        if self
            .limit
            .is_some_and(|limit| self.seconds() >= f64::from(limit))
            || self.expires.is_some_and(|at| at <= self.clock.now())
        {
            return BuildResult::Failed {
                output: std::path::PathBuf::new(),
                usage: ignite_core::protocol::Usage::default(),
            };
        }
        let built = self.builds.ensure_for(tree, product, packages, who);
        if let BuildResult::Built { usage, .. } | BuildResult::Failed { usage, .. } = &built {
            self.charge(usage.cpu_s);
        }
        built
    }
}
