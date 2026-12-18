//! A native sweep counts every listed check. An off switch leaves a gap.
use crate::checks::{CheckRun, Checks, Failure, Keyed, RunOptions, adapters};
use crate::server::Context;
use ignite_core::ids::{CheckName, Commit, TreeId};
use ignite_core::manifest::{Family, Kind};
use ignite_core::protocol::{
    Class, Outcome,
    hub::{
        CachedResult, CheckState, ExplorationFind, IncompleteReason, RunStage, output_tail,
    },
};
use ignite_core::tipround::native;
use ignite_core::traits::{CommandSpec, Error, Launcher, Reserve, Result, RunResult};
use std::path::Path;
use std::sync::Arc;

#[derive(Default)]
struct Sweep {
    passed: u32,
    total: u32,
    failed: Option<CheckName>,
    failures: Vec<native::Failure>,
    incomplete: Option<String>,
    findings: Vec<(String, Failure)>,
}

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
        // The runner discards the command interrupted by a stop. Earlier
        // batches have settled, including any confirmed failures.
        let stopped = crate::steps::stop_requested();
        let missing_manifest = !stopped && matches!(result, Err(Error::NotFound(_)));
        let Sweep {
            passed,
            total,
            failed,
            failures,
            incomplete,
            findings,
        } = result.unwrap_or_else(|error| Sweep {
            incomplete: Some(error.to_string()),
            ..Sweep::default()
        });
        // Report only after checking the pin and cancellation. Until the hub
        // accepts every finding, keep the assignment due at the same commit.
        for (replay, failure) in findings {
            ctx.hub.find(&self.finding(ctx, &target, replay, failure))?;
        }
        Ok(ignite_core::tipround::native::Request::Report {
            family: job.schedule.family.clone(),
            platform: job.schedule.platform,
            target,
            attempt: job.attempt,
            passed,
            total,
            failed,
            failures,
            incomplete: if stopped {
                Some("native sweep stopped".into())
            } else {
                incomplete
            },
            missing_manifest,
        })
    }

    fn finding(
        &self,
        ctx: &Context,
        target: &Commit,
        replay: String,
        failure: Failure,
    ) -> ExplorationFind {
        let output = diagnostic(&failure);
        ExplorationFind {
            check: failure.check,
            machine: ctx.machine.clone(),
            host: self.settings.hostname.clone(),
            commit: target.clone(),
            replay,
            output,
        }
    }

    #[cfg(test)]
    pub(crate) fn run_native(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        reserve: bool,
    ) -> Result<(u32, u32, Option<CheckName>, Option<String>)> {
        let sweep = self.run_selection(ctx, tree, family, reserve, None)?;
        Ok((sweep.passed, sweep.total, sweep.failed, sweep.incomplete))
    }

    fn run_selection(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        reserve: bool,
        selected: Option<&Vec<CheckName>>,
    ) -> Result<Sweep> {
        let (checks, open) = self.open_for(ctx, tree, RunStage::TipAfter)?;
        let declaration = checks
            .families()
            .find_map(|(name, f)| (name == family).then_some(f))
            .filter(|f| {
                if let Some(names) = selected {
                    ctx.config.family_shares()
                        && !names.is_empty()
                        && f.kind == Kind::Regression
                        && !f.scheduled(&ctx.config)
                        && !f.builds
                } else {
                    f.scheduled(&ctx.config)
                }
            });
        let Some(declaration) =
            declaration.filter(|_| !crate::manifests::schedule_policy_changed(ctx))
        else {
            return Err(Error::NotFound(
                "native family unavailable on this master".into(),
            ));
        };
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
            // The adapter must validate the local measurement for this commit.
            rerun: declaration.schedule_commit,
            ticket: None,
            session: None,
        };
        // A sweep that yielded its turn, or was stopped by a landing, resumes on its pin from
        // the checks that already passed with exactly these inputs. A failure runs again, and
        // so does a check an audit made uncached.
        let reusable = |keyed: &Keyed, hit: &CachedResult| {
            hit.outcome == Outcome::Pass
                && hit.key == keyed.key
                && states.get(&keyed.listed.check) != Some(&CheckState::Uncached)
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
        // A sweep can run for hours. The runner stores each bounded batch's results before the
        // next command starts (see `split::native_batches`), so a stop or a daemon restart
        // loses at most the batch in flight, and a later attempt at the same commit reuses the
        // stored passes.
        checks.run_prepared_keeping(&ctx, &open, prepared, &options, &mut run, None, &reusable);
        Ok(Sweep::from_run(
            &run,
            family,
            declaration,
            total,
            selected.as_ref().map(std::collections::HashSet::len),
        ))
    }
}

impl Sweep {
    fn from_run(
        run: &CheckRun,
        family: &str,
        declaration: &Family,
        total: usize,
        selected_count: Option<usize>,
    ) -> Self {
        let passed = run
            .outcomes
            .iter()
            .filter(|(_, o)| *o == Outcome::Pass)
            .count();
        let mut failures = Vec::new();
        let mut findings = Vec::new();
        let exploration = declaration.kind == Kind::Exploration;
        let command = declaration.run.as_deref().unwrap_or_default();
        for failure in run.failures.iter().filter(|f| f.outcome == Outcome::Fail) {
            if exploration {
                let replay = adapters::jsonl_run(command, &[&failure.check]).join(" ");
                findings.push((replay, failure.clone()));
            } else if let Some(key) = run.failed_keys.iter().find(|k| k.check == failure.check) {
                failures.push(native::Failure {
                    key: key.clone(),
                    output: diagnostic(failure),
                });
            }
        }
        let failed = failures
            .first()
            .map(|f| f.key.check.clone())
            .or_else(|| findings.first().map(|(_, f)| f.check.clone()));
        let incomplete = (selected_count.is_some_and(|count| count != total)
            || (exploration
                && (run
                    .authoritative_listings
                    .get(family)
                    .is_none_or(|names| names.len() != total)
                    || run.passed_keys.len() != total))
            || !run.passed()
            || passed != total
            || total == 0)
            .then(|| match incomplete_cause(run, family) {
                Some(cause) => format!("{INCOMPLETE}: {cause}"),
                None => INCOMPLETE.to_string(),
            });
        Self {
            passed: passed as u32,
            total: total as u32,
            failed,
            failures,
            incomplete,
            findings,
        }
    }
}

const INCOMPLETE: &str = "the native suite has missing, disabled or incomplete checks";

/// Why a sweep's run left checks without a verdict, for the hub's coverage row. The run's log
/// stays on the host, so without this a run that ended with no outcome showed no cause.
fn incomplete_cause(run: &CheckRun, family: &str) -> Option<String> {
    if let Some((product, _)) = run.build_failures.first() {
        return Some(format!("the build of {product} failed"));
    }
    if let Some((_, product)) = run.listing_build_failures.iter().find(|(f, _)| f == family) {
        return Some(format!("the listing's build of {product} failed"));
    }
    if run.incomplete_families.iter().any(|(f, _)| f == family) {
        return Some("the listing failed every try".into());
    }
    let unreported = run
        .failures
        .iter()
        .find(|f| f.outcome == Outcome::Incomplete)?;
    let why = match unreported.reason {
        Some(IncompleteReason::CannotRun) => "said it cannot run on this machine",
        Some(IncompleteReason::Hung) => "ran past its hang limit",
        Some(IncompleteReason::BuildFailed) => "lost a build it needs",
        Some(IncompleteReason::InvalidEntry) => "has an invalid manifest entry",
        Some(IncompleteReason::NotListed) => "was not listed",
        Some(IncompleteReason::Unreported) | None => "ended with no outcome",
    };
    // The last line of the output usually names what stopped the command.
    let last = diagnostic(unreported)
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .map(|line| format!(": {}", line.trim()))
        .unwrap_or_default();
    Some(format!("{} {why}{last}", unreported.check))
}

fn diagnostic(failure: &Failure) -> String {
    failure
        .output
        .as_ref()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| output_tail(&text))
        .or_else(|| failure.message.as_deref().and_then(output_tail))
        .or_else(|| failure.at.as_deref().and_then(output_tail))
        .unwrap_or_default()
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A client sweep on cygnus ended after 203 seconds with 0 of 4 checks passed, and the
    /// hub's row said only that checks were incomplete. The report now names the cause.
    #[test]
    fn an_incomplete_sweep_reports_why_its_checks_have_no_verdict() {
        let check = CheckName::new("sweeps:specs::every_moment").unwrap();
        let mut run = CheckRun {
            failures: vec![Failure {
                check: check.clone(),
                outcome: Outcome::Incomplete,
                at: None,
                message: Some("compiling\nerror: linker `cc` was killed\n".into()),
                output: None,
                reason: Some(IncompleteReason::Unreported),
            }],
            ..CheckRun::default()
        };
        assert_eq!(
            incomplete_cause(&run, "sweeps").as_deref(),
            Some("sweeps:specs::every_moment ended with no outcome: error: linker `cc` was killed")
        );
        run.build_failures = vec![("client-tests".into(), "build.log".into())];
        assert_eq!(
            incomplete_cause(&run, "sweeps").as_deref(),
            Some("the build of client-tests failed")
        );
        assert_eq!(incomplete_cause(&CheckRun::default(), "sweeps"), None);
    }
}
