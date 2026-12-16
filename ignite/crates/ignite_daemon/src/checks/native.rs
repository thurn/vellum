//! A native sweep counts every listed check. An off switch leaves a gap.
use crate::checks::{CheckRun, Checks, Failure, Keyed, Prepared, RunOptions, adapters};
use crate::server::Context;
use ignite_core::ids::{CheckName, Commit, TreeId};
use ignite_core::manifest::{Family, Kind};
use ignite_core::protocol::{
    Class, Outcome,
    hub::{CachedResult, CheckState, ExplorationFind, RunStage, output_tail},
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
        // A stop can arrive while a command is writing results. A failure or a
        // missing manifest would make the hub abandon the pinned target.
        if crate::steps::stop_requested() {
            result = Err(Error::Conflict("native sweep stopped".into()));
        }
        let missing_manifest = matches!(result, Err(Error::NotFound(_)));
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
            incomplete,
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
        // A run stores its results only when it settles, so a sweep run as one piece kept
        // nothing when a daemon restart ended it partway, and the next attempt at the same
        // commit started over. The Linux client matrix needs hours on its one core, longer
        // than the daemon ran between releases, so it never finished. Each part now settles
        // alone, and a later attempt reuses the finished parts' passes.
        for part in parts(prepared, SWEEP_PART) {
            if crate::steps::stop_requested() {
                break;
            }
            checks.run_prepared_keeping(&ctx, &open, part, &options, &mut run, None, &reusable);
        }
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
            .then(|| "the native suite has missing, disabled or incomplete checks".to_string());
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

/// How many checks of a native sweep run, and have their results stored, together. At the
/// client matrix's pace on one core, a part takes a few minutes, which is all a sweep loses
/// when it is ended partway.
#[cfg(not(test))]
const SWEEP_PART: usize = 10_000;
/// Tests store each check's result before the next check runs.
#[cfg(test)]
const SWEEP_PART: usize = 1;

/// Splits each family's checks into runs of at most `size`, in listed order. A family's
/// unresolved checks go with its first part.
fn parts(prepared: Vec<Prepared>, size: usize) -> Vec<Vec<Prepared>> {
    let mut parts = Vec::new();
    for Prepared {
        family,
        keyed,
        broken,
    } in prepared
    {
        let mut keyed = keyed.into_iter();
        let mut broken = Some(broken);
        loop {
            let piece: Vec<_> = keyed.by_ref().take(size.max(1)).collect();
            let broken = broken.take().unwrap_or_default();
            if piece.is_empty() && broken.is_empty() {
                break;
            }
            parts.push(vec![Prepared {
                family: family.clone(),
                keyed: piece,
                broken,
            }]);
        }
    }
    parts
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
