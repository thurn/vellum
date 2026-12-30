//! The result keys and cached results of [`super::CacheGate`].

use std::path::Path;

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
                    seen_at: None,
                    took_ms: 0,
                });
                continue;
            }
            let key = key(ctx, &tree.path, name, paths);
            if self.unbuildable(ctx, &tree.path, name) {
                ran.push((*name).to_owned());
                verdicts.push(CheckVerdict {
                    check: key.check.clone(),
                    outcome: Outcome::Incomplete,
                    absent: false,
                    failed_key: None,
                    platform: None,
                    inputs: paths.iter().map(|path| (*path).to_owned()).collect(),
                    comparison_patterns: None,
                    output: format!("{name} does not compile at {}", tree.path.display()),
                    build_failed: true,
                    seen_at: None,
                    took_ms: took_ms(name),
                });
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
