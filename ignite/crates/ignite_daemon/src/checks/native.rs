//! A native sweep counts every listed check. An off switch leaves a gap.
use crate::checks::{CheckRun, Checks, RunOptions};
use crate::server::Context;
use ignite_core::ids::{CheckName, TreeId};
use ignite_core::protocol::{
    Class, Outcome,
    hub::{CheckState, RunStage},
};
use ignite_core::traits::{CommandSpec, Error, Launcher, Reserve, Result, RunResult};
use std::path::Path;
use std::sync::Arc;

impl Checks {
    pub(crate) fn run_native(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        reserve: bool,
    ) -> Result<(u32, u32, Option<CheckName>, Option<String>)> {
        let (checks, open) = self.open(ctx, tree)?;
        if !checks
            .families()
            .any(|(name, f)| name == family && f.scheduled(&ctx.config))
            || crate::manifests::candidate_policy_changed(ctx)
        {
            return Err(Error::NotFound(
                "native family unavailable on this master".into(),
            ));
        }
        let mut ctx = ctx.clone();
        if reserve {
            ctx.launcher = Arc::new(Reserved(ctx.launcher.clone()));
        }
        let states = checks.check_states(family)?;
        let options = RunOptions {
            verb: "native".into(),
            class: Class::Idle,
            stage: RunStage::TipAfter,
            reserve: reserve.then_some(Reserve::TipRound),
            rerun: states.values().any(|state| *state == CheckState::Uncached),
            ticket: None,
            session: None,
        };
        let mut run = CheckRun::default();
        let mut prepared = checks.prepare(&ctx, &open, &[family], &options, &mut run);
        let total: usize = prepared
            .iter()
            .map(|p| p.keyed.len() + p.broken.len())
            .sum();
        for p in &mut prepared {
            p.keep(
                |check| states.get(check) != Some(&CheckState::Off),
                &mut run,
            );
        }
        checks.run_prepared(&ctx, &open, prepared, &options, &mut run);
        let passed = run
            .outcomes
            .iter()
            .filter(|(_, o)| *o == Outcome::Pass)
            .count();
        let failed = run
            .outcomes
            .iter()
            .find(|(_, o)| *o == Outcome::Fail)
            .map(|(check, _)| check.clone());
        let incomplete = (!run.passed() || passed != total || total == 0)
            .then(|| "the native suite has missing, disabled or incomplete checks".to_string());
        Ok((passed as u32, total as u32, failed, incomplete))
    }
}

/// A late platform check gets one of the cores available to tip rounds.
/// A new candidate's build still gets first use of that reserve.
struct Reserved(Arc<dyn Launcher>);

fn one_core(spec: &CommandSpec) -> CommandSpec {
    CommandSpec {
        cores: 1,
        grows: false,
        reserve: Some(Reserve::TipRound),
        class: Class::Tip,
        ..spec.clone()
    }
}

impl Launcher for Reserved {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.0.run(&one_core(spec))
    }
    fn run_with_output(&self, spec: &CommandSpec, output: &dyn Fn(&Path)) -> RunResult {
        self.0.run_with_output(&one_core(spec), output)
    }
    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        self.0.run_until(&one_core(spec), cancelled)
    }
}
