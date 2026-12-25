//! A native sweep counts every listed check. An off switch leaves a gap.
use crate::checks::{CheckRun, Checks, Failure, Keyed, RunOptions, adapters};
use crate::server::Context;
use ignite_core::ids::{CheckName, Commit, TreeId};
use ignite_core::manifest::{Family, Kind};
use ignite_core::protocol::{
    Class, Outcome,
    hub::{CachedResult, CheckState, ExplorationFind, IncompleteReason, RunStage, output_tail},
};
use ignite_core::tipround::native;
use ignite_core::traits::{CommandSpec, Error, Launcher, Reserve, Result, RunResult};
use std::path::Path;
use std::sync::Arc;

#[derive(Default)]
struct Sweep {
    passed: u32,
    /// Exploration checks that found a fault.
    found: u32,
    total: u32,
    failed: Option<CheckName>,
    failures: Vec<native::Failure>,
    incomplete: Option<String>,
    findings: Vec<(String, Failure)>,
    /// A build failed, or the family's `list` command did, so the pin itself is in the way.
    blocked: bool,
    /// Something outside the sweep ended a check command, so the attempt was interrupted.
    ended_outside: bool,
    /// The check that failed in an earlier attempt passed in this one.
    repaired: bool,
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
                reserve.then(|| job.cores(ctx.clock.now())),
                job.rotation.then_some(&job.selected),
                job.failure.as_deref().filter(|_| job.failing()),
            )
        } else {
            Err(wrong())
        };
        if !at_target() || crate::manifests::schedule_policy_changed(ctx) {
            result = Err(wrong());
        }
        // The runner discards the command interrupted by a stop. Earlier
        // batches have settled, including any confirmed failures.
        let stop_requested = crate::steps::stop_requested();
        let missing_manifest = !stop_requested && matches!(result, Err(Error::NotFound(_)));
        let Sweep {
            passed,
            found,
            total,
            failed,
            failures,
            incomplete,
            findings,
            blocked,
            ended_outside,
            repaired,
        } = result.unwrap_or_else(|error| Sweep {
            incomplete: Some(error.to_string()),
            ..Sweep::default()
        });
        // Report only after checking the pin and cancellation. Until the hub
        // accepts every finding, keep the assignment due at the same commit.
        // The hub keeps a stopped attempt's commit and does not count it as stuck.
        let stopped = stop_requested || ended_outside;
        for (replay, failure) in findings {
            ctx.hub.find(&self.finding(ctx, &target, replay, failure))?;
        }
        Ok(ignite_core::tipround::native::Request::Report {
            family: job.schedule.family.clone(),
            platform: job.schedule.platform,
            target,
            attempt: job.attempt,
            passed,
            found,
            total,
            failed,
            failures,
            incomplete: if stop_requested {
                Some("native sweep stopped".into())
            } else if ended_outside {
                Some("the sweep's check command was ended from outside".into())
            } else {
                incomplete
            },
            blocked: (blocked && !stopped).then_some(native::Blocker::Build),
            missing_manifest,
            stopped,
            repaired,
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
            recheck: None,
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
        let sweep = self.run_selection(ctx, tree, family, reserve.then_some(1), None, None)?;
        Ok((sweep.passed, sweep.total, sweep.failed, sweep.incomplete))
    }

    /// `reserve` is the most cores of the tip reserve each command and build may use, or `None`
    /// for a sweep that runs as idle work. `failing` is the check that failed in an earlier
    /// attempt. It runs first, so a repair shows at once and not hours into a long matrix.
    fn run_selection(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        reserve: Option<u32>,
        selected: Option<&Vec<CheckName>>,
        failing: Option<&str>,
    ) -> Result<Sweep> {
        let reading = crate::steps::during(format!("reading the checks of {family}"));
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
        if let Some(cores) = reserve {
            crate::steps::set_sweep_cores(cores);
            ctx.launcher = Arc::new(Reserved {
                launcher: ctx.launcher.clone(),
                cores,
            });
        }
        let states = checks.check_states(family)?;
        let options = RunOptions {
            verb: "native".into(),
            class: Class::Idle,
            stage: RunStage::TipAfter,
            reserve: reserve.map(|_| Reserve::Sweep),
            // The adapter must validate the local measurement for this commit.
            rerun: declaration.schedule_commit,
            ticket: None,
            session: None,
        };
        // A sweep that yielded its turn, or was stopped by a landing, resumes on its pin from
        // the checks that already passed with exactly these inputs. A regression failure runs
        // again, and so does a check an audit made uncached. An exploration check is never
        // played twice on the same inputs, so the fault it found is still its verdict.
        let exploration = declaration.kind == Kind::Exploration;
        let reusable = |keyed: &Keyed, hit: &CachedResult| {
            (hit.outcome == Outcome::Pass || (exploration && hit.outcome == Outcome::Fail))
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
            p.keyed
                .sort_by_key(|k| Some(k.listed.check.as_str()) != failing);
        }
        // A sweep can run for hours. The runner stores each bounded batch's results before the
        // next command starts (see `split::native_batches`), so a stop or a daemon restart
        // loses at most the batch in flight, and a later attempt at the same commit reuses the
        // stored passes.
        drop(reading);
        checks.run_prepared_keeping(&ctx, &open, prepared, &options, &mut run, None, &reusable);
        let mut sweep = Sweep::from_run(
            &run,
            family,
            declaration,
            total,
            selected.as_ref().map(std::collections::HashSet::len),
        );
        sweep.repaired = run
            .passed_keys
            .iter()
            .any(|key| Some(key.check.as_str()) == failing);
        Ok(sweep)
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
        let failed = failures.first().map(|f| f.key.check.clone());
        let incomplete = (selected_count.is_some_and(|count| count != total)
            || (exploration
                && (run
                    .authoritative_listings
                    .get(family)
                    .is_none_or(|names| names.len() != total)
                    || run.passed_keys.len() + findings.len() != total))
            || !run.answered(exploration)
            || passed + findings.len() != total
            || total == 0)
            .then(|| {
                unfinished(run, family).unwrap_or_else(|| {
                    "the native suite has missing, disabled or incomplete checks".to_owned()
                })
            });
        Self {
            passed: passed as u32,
            found: findings.len() as u32,
            total: total as u32,
            failed,
            failures,
            incomplete,
            findings,
            ended_outside: run.ended_outside,
            repaired: false,
            blocked: !run.build_failures.is_empty()
                || !run.listing_build_failures.is_empty()
                || run.incomplete_families.iter().any(|(f, _)| f == family),
        }
    }
}

/// Why a sweep that gave no verdict on every check did not finish, in the order an operator
/// would fix it: checks killed as hung, then a failed listing or build, then any other check
/// left without a verdict, with a diagnostic from its output. `None` when every check has a
/// verdict and only a failure or a disabled check is missing.
fn unfinished(run: &CheckRun, family: &str) -> Option<String> {
    let incomplete = || {
        run.failures
            .iter()
            .filter(|f| f.outcome == Outcome::Incomplete)
    };
    let hung: Vec<&Failure> = incomplete()
        .filter(|f| f.reason == Some(IncompleteReason::Hung))
        .collect();
    if let Some(first) = hung.first() {
        let how = first.message.as_deref().unwrap_or("hung");
        return Some(if hung.len() == 1 {
            format!("`{}` was killed: {how}", first.check)
        } else {
            format!(
                "{} checks were killed as hung, first `{}`: {how}",
                hung.len(),
                first.check
            )
        });
    }
    if let Some((_, output)) = run.incomplete_families.iter().find(|(f, _)| f == family) {
        return Some(format!("its `list` command failed{}", said(output)));
    }
    if let Some((_, product)) = run.listing_build_failures.iter().find(|(f, _)| f == family) {
        let detail = run
            .build_failures
            .iter()
            .find(|(name, _)| name == product)
            .map(|(_, output)| said(output))
            .unwrap_or_default();
        return Some(format!("the listing's build of `{product}` failed{detail}"));
    }
    if let Some((product, output)) = run.build_failures.first() {
        return Some(format!("the build of `{product}` failed{}", said(output)));
    }
    let first = incomplete().next()?;
    let why = match first.reason {
        Some(IncompleteReason::CannotRun) => "said it cannot run on this machine",
        Some(IncompleteReason::Hung) => "ran past its hang limit",
        Some(IncompleteReason::BuildFailed) => "lost a build it needs",
        Some(IncompleteReason::InvalidEntry) => "has an invalid manifest entry",
        Some(IncompleteReason::NotListed) => "was not listed",
        Some(IncompleteReason::Unreported) | None => "ended with no outcome",
    };
    let detail = detail(&diagnostic(first));
    Some(format!("`{}` {why}{detail}", first.check))
}

fn said(path: &Path) -> String {
    std::fs::read_to_string(path)
        .map(|text| detail(&text))
        .unwrap_or_default()
}

/// Cargo can write pages of fingerprint tracing after the compiler error. Prefer the
/// diagnostic to Cargo's final summary, then fall back to the last useful line.
fn detail(text: &str) -> String {
    let mut last = None;
    let mut summary = None;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.contains("cargo::core::compiler::fingerprint") {
            continue;
        }
        last = Some(line);
        if line.starts_with("error: could not compile") {
            summary = Some(line);
        } else if line.starts_with("error[")
            || line.starts_with("error:")
            || line.contains(" error:")
        {
            return format!(": {}", line.chars().take(300).collect::<String>());
        }
    }
    summary
        .or(last)
        .map(|line| format!(": {}", line.chars().take(300).collect::<String>()))
        .unwrap_or_default()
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

/// A late platform check gets up to `cores` of the cores kept for tip rounds, one while a round
/// wants the others (`Reserve::Sweep`).
struct Reserved {
    launcher: Arc<dyn Launcher>,
    cores: u32,
}

impl Reserved {
    fn spec(&self, spec: &CommandSpec) -> CommandSpec {
        CommandSpec {
            cores: spec.cores.min(self.cores),
            grows: spec.grows && self.cores > 1,
            reserve: Some(Reserve::Sweep),
            class: Class::Tip,
            ..spec.clone()
        }
    }
}

impl Launcher for Reserved {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.launcher.run(&self.spec(spec))
    }
    fn run_with_output(&self, spec: &CommandSpec, output: &dyn Fn(&Path)) -> RunResult {
        self.launcher.run_with_output(&self.spec(spec), output)
    }
    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        self.launcher.run_until(&self.spec(spec), cancelled)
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
            unfinished(&run, "sweeps").as_deref(),
            Some(
                "`sweeps:specs::every_moment` ended with no outcome: error: linker `cc` was killed"
            )
        );
        run.build_failures = vec![("client-tests".into(), "build.log".into())];
        assert_eq!(
            unfinished(&run, "sweeps").as_deref(),
            Some("the build of `client-tests` failed")
        );
        // A hang kill comes first: on jarvis, every frame-limits run was killed by its hang
        // limit, and the hub said only that the suite had incomplete checks.
        run.failures.push(Failure {
            check: CheckName::new("sweeps:frames").unwrap(),
            outcome: Outcome::Incomplete,
            at: None,
            message: Some("hung: ended at its hang limit after 900 s".into()),
            output: None,
            reason: Some(IncompleteReason::Hung),
        });
        assert_eq!(
            unfinished(&run, "sweeps").as_deref(),
            Some("`sweeps:frames` was killed: hung: ended at its hang limit after 900 s")
        );
        assert_eq!(unfinished(&CheckRun::default(), "sweeps"), None);
    }
}
