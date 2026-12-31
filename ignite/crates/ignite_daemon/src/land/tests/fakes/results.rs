//! The result keys and cached results of [`super::CacheGate`].

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::Ordering;

use ignite_core::ids::{CheckName, InputHash, RecordId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{NewResult, ResultKey};

use super::{CacheGate, hex};
use crate::checks::RunOptions;
use crate::land::both_sides::Sides;
use crate::land::env::{CheckVerdict, GateTree};
use crate::server::Context;

/// The key of `name`, which reads `paths`, in the tree at `path`.
pub fn key(ctx: &Context, path: &Path, name: &str, paths: &[&str]) -> ResultKey {
    let paths: Vec<String> = paths.iter().map(|p| (*p).to_owned()).collect();
    let ids = ctx.git.object_ids(path, &paths).unwrap();
    ResultKey {
        check: CheckName::new(name).unwrap(),
        hash: InputHash::new(format!("{}{}", hex(&format!("{ids:?}")), "0".repeat(24))).unwrap(),
        platform: None,
    }
}

/// Stores `outcome` for `key` in the hub's result cache.
pub fn store(ctx: &Context, key: &ResultKey, outcome: Outcome) {
    let new = NewResult {
        key: key.clone(),
        outcome,
        machine: ctx.machine.clone(),
        record: RecordId(0),
        output: None,
        tail: None,
        cost: ignite_core::protocol::hub::ResultCost::default(),
        areas: Vec::new(),
        stage: None,
    };
    ctx.hub.store(&[new]).unwrap();
}

impl CacheGate {
    /// Whether every file an `unbuildable_with` rule for `name` names holds its text in the
    /// tree at `path`.
    pub(super) fn unbuildable(&self, ctx: &Context, path: &Path, name: &str) -> bool {
        !self.broken_rules(ctx, path, name).is_empty()
    }

    /// What the compiler says of each such rule.
    pub(super) fn compile_errors(
        &self,
        ctx: &Context,
        path: &Path,
        name: &str,
    ) -> BTreeSet<String> {
        if self.silent_builds.load(Ordering::SeqCst) {
            return BTreeSet::new();
        }
        self.broken_rules(ctx, path, name)
    }

    /// A compiler error for each such rule, which names its files.
    fn broken_rules(&self, ctx: &Context, path: &Path, name: &str) -> BTreeSet<String> {
        let rules = self.unbuildable_with.lock().unwrap();
        let holds = rules.iter().filter(|(check, files)| {
            *check == name
                && files.iter().all(|(file, text)| {
                    ctx.git
                        .object_ids(path, &[(*file).to_owned()])
                        .unwrap()
                        .iter()
                        .any(|(_, oid)| oid.as_str() == hex(text))
                })
        });
        holds
            .map(|(_, files)| {
                let files: Vec<&str> = files.iter().map(|(file, _)| *file).collect();
                format!("error: {} does not compile", files.join(" with "))
            })
            .collect()
    }

    /// Only selected checks publish inputs and run, just as in the real replay.
    pub(super) fn selected(
        &self,
        checks: &[CheckName],
        families: &[String],
        both: Option<&Sides>,
    ) -> Vec<CheckName> {
        let mut named = checks.to_vec();
        // No world here deletes a file, so every path either side edits is present.
        let touching = both.map(|s| s.at(s.change.iter().chain(&s.landed).map(String::as_str)));
        for (name, paths) in &self.checks {
            let check = CheckName::new(*name).unwrap();
            let wanted = families.iter().any(|f| f == check.family())
                && touching
                    .as_ref()
                    .is_none_or(|t| t.both(paths.iter().copied()));
            if wanted && !named.contains(&check) {
                named.push(check);
            }
        }
        named
    }

    pub(super) fn diagnostics(
        &self,
        ctx: &Context,
        path: &Path,
        check: &CheckName,
    ) -> Option<String> {
        if !self
            .package_families
            .lock()
            .unwrap()
            .contains(&check.family())
        {
            return None;
        }
        let name = check.as_str();
        Some(
            self.broken_by
                .lock()
                .unwrap()
                .iter()
                .filter(|&&(check, file, text)| {
                    check == name
                        && ctx
                            .git
                            .object_ids(path, &[file.to_owned()])
                            .unwrap()
                            .iter()
                            .any(|(_, oid)| oid.as_str() == hex(text))
                })
                .map(|(_, file, _)| format!("warning in {file}"))
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }

    /// The verdict of a check whose build fails in the tree at `path`.
    fn unbuilt(
        &self,
        ctx: &Context,
        path: &Path,
        (name, reads): (&str, &[&str]),
        took_ms: u64,
    ) -> CheckVerdict {
        let errors = self.compile_errors(ctx, path, name);
        let said = Vec::from_iter(errors.iter().map(String::as_str)).join("\n\n");
        CheckVerdict {
            check: CheckName::new(name).unwrap(),
            outcome: Outcome::Incomplete,
            absent: false,
            failed_key: None,
            platform: None,
            inputs: reads.iter().map(|path| (*path).to_owned()).collect(),
            comparison_patterns: None,
            output: format!("{name} does not compile at {}\n{said}", path.display()),
            build_failed: true,
            compile_errors: errors,
            seen_at: None,
            took_ms,
        }
    }

    /// What each of `checks` says of the files in `path`, leaving the cache as it was.
    pub(super) fn judged(
        &self,
        ctx: &Context,
        path: &Path,
        checks: &[CheckName],
    ) -> Vec<CheckVerdict> {
        let named = |name: &str| checks.iter().any(|check| check.as_str() == name);
        let judged = self.checks.iter().filter(|(name, _)| named(name));
        judged
            .map(|(name, paths)| {
                let key = key(ctx, path, name, paths);
                let outcome = if self.broken(ctx, path, name) {
                    Outcome::Fail
                } else {
                    Outcome::Pass
                };
                CheckVerdict {
                    check: key.check.clone(),
                    outcome,
                    absent: false,
                    failed_key: (outcome == Outcome::Fail).then_some(key),
                    platform: None,
                    inputs: paths.iter().map(|path| (*path).to_owned()).collect(),
                    comparison_patterns: Some([].into()),
                    output: format!("{name} at {}", path.display()),
                    build_failed: false,
                    compile_errors: BTreeSet::new(),
                    seen_at: None,
                    took_ms: 0,
                }
            })
            .collect()
    }

    pub(super) fn run_selected(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        options: &RunOptions,
    ) -> Vec<CheckVerdict> {
        if options.verb == crate::land::attribution::NAME {
            let hook = self.on_historical_check.lock().unwrap().take();
            if let Some(hook) = hook {
                hook();
            }
        }
        let started = ctx.clock.now();
        let checks = self.starting(checks, options);
        let whole_s = ctx.clock.now().seconds_since(started);
        let times = self.took.lock().unwrap().clone();
        let took_ms = |name: &str| {
            let own = times.iter().find(|(check, _)| *check == name);
            (own.map_or(whole_s, |(_, seconds)| *seconds) * 1000.0) as u64
        };
        let mut verdicts = Vec::new();
        let mut ran = Vec::new();
        for (name, paths) in &self.checks {
            if !checks.iter().any(|c| c.as_str() == *name) {
                continue;
            }
            if self.absent(ctx, &tree.path, name) {
                verdicts.push(CheckVerdict {
                    check: CheckName::new(*name).unwrap(),
                    outcome: Outcome::Incomplete,
                    absent: true,
                    failed_key: None,
                    platform: None,
                    inputs: Vec::new(),
                    comparison_patterns: None,
                    output: String::new(),
                    build_failed: false,
                    compile_errors: BTreeSet::new(),
                    seen_at: None,
                    took_ms: 0,
                });
                continue;
            }
            let key = key(ctx, &tree.path, name, paths);
            if self.unbuildable(ctx, &tree.path, name) {
                ran.push((*name).to_owned());
                verdicts.push(self.unbuilt(ctx, &tree.path, (name, paths), took_ms(name)));
                continue;
            }
            let hits = ctx.hub.lookup(std::slice::from_ref(&key)).unwrap();
            let outcome = if self.incomplete(ctx, &tree.path, name) {
                ran.push((*name).to_owned());
                Outcome::Incomplete
            } else if let Some(hit) = &hits[0] {
                hit.outcome
            } else {
                ran.push((*name).to_owned());
                let outcome = if self.broken(ctx, &tree.path, name) {
                    Outcome::Fail
                } else {
                    Outcome::Pass
                };
                store(ctx, &key, outcome);
                outcome
            };
            let output = self
                .diagnostic
                .lock()
                .unwrap()
                .clone()
                .or_else(|| self.diagnostics(ctx, &tree.path, &key.check))
                .unwrap_or_else(|| format!("{name} at {}", tree.path.display()));
            verdicts.push(CheckVerdict {
                check: key.check.clone(),
                outcome,
                absent: false,
                failed_key: (outcome == Outcome::Fail).then_some(key),
                platform: None,
                inputs: paths.iter().map(|path| (*path).to_owned()).collect(),
                comparison_patterns: (!self.unproven_inputs.lock().unwrap().contains(name))
                    .then_some([].into()),
                output,
                build_failed: false,
                compile_errors: BTreeSet::new(),
                seen_at: None,
                took_ms: took_ms(name),
            });
        }
        self.checks_runs
            .lock()
            .unwrap()
            .push((tree.path.clone(), ran));
        verdicts
    }
}
