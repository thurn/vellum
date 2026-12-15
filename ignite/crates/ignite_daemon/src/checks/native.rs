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
    /// Run a leased suite only at the assigned commit. The cloud worker
    /// additionally checks that no files changed before accepting evidence.
    pub fn native_report(
        &self,
        ctx: &Context,
        tree: &TreeId,
        job: &ignite_core::tipround::native::Coverage,
        reserve: bool,
    ) -> Result<ignite_core::tipround::native::Request> {
        let target = job
            .target
            .clone()
            .ok_or_else(|| Error::Invalid("missing native assignment".into()))?;
        let at_target = || {
            self.trees
                .path(tree)
                .and_then(|path| self.trees.head(&path).ok())
                .as_ref()
                == Some(&target)
        };
        let wrong = || Error::Conflict("the checkout does not match its assigned master".into());
        let mut result = if at_target() {
            self.run_selection(
                ctx,
                tree,
                &job.schedule.family,
                reserve,
                job.rotation.then_some(&job.selected),
            )
        } else {
            Err(wrong())
        };
        if !at_target() || crate::manifests::schedule_policy_changed(ctx) {
            result = Err(wrong());
        }
        // A stop can arrive while a command is writing results. A failure or a
        // missing manifest would make the hub abandon the pinned target.
        if crate::steps::stop_requested() {
            result = Err(Error::Conflict("native sweep stopped".into()));
        }
        let missing_manifest = matches!(result, Err(Error::NotFound(_)));
        let (passed, total, failed, incomplete) =
            result.unwrap_or_else(|error| (0, 0, None, Some(error.to_string())));
        Ok(ignite_core::tipround::native::Request::Report {
            family: job.schedule.family.clone(),
            platform: job.schedule.platform,
            target,
            attempt: job.attempt,
            passed,
            total,
            failed,
            incomplete,
            missing_manifest,
        })
    }

    #[cfg(test)]
    pub(crate) fn run_native(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        reserve: bool,
    ) -> Result<(u32, u32, Option<CheckName>, Option<String>)> {
        self.run_selection(ctx, tree, family, reserve, None)
    }

    fn run_selection(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        reserve: bool,
        selected: Option<&Vec<CheckName>>,
    ) -> Result<(u32, u32, Option<CheckName>, Option<String>)> {
        let (checks, open) = self.open_for(ctx, tree, RunStage::TipAfter)?;
        if !checks.families().any(|(name, f)| {
            name == family
                && if let Some(names) = selected {
                    ctx.config.family_shares()
                        && !names.is_empty()
                        && !f.scheduled(&ctx.config)
                        && !f.builds
                } else {
                    f.scheduled(&ctx.config)
                }
        }) || crate::manifests::schedule_policy_changed(ctx)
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
        let selected = selected.map(|names| names.iter().collect::<std::collections::HashSet<_>>());
        if let Some(names) = &selected {
            for p in &mut prepared {
                p.keep(|check| names.contains(check), &mut run);
            }
        }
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
        let incomplete = (selected.is_some_and(|s| s.len() != total)
            || !run.passed()
            || passed != total
            || total == 0)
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
