//! Targeted held-check verification for [`CacheGate`] in landing tests.

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use ignite_core::ids::{CheckName, Oid};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;

use super::{CacheGate, key, store};
use crate::checks::{Carried, CheckRun, Failure, RunOptions};
use crate::land::env::GateTree;
use crate::land::stale::{ActiveReads, ReadPaths};
use crate::server::Context;

/// The families of `judged` that listed and whose every check passed, as the real gate names
/// them in `GateRun::finished`.
pub(super) fn finished(judged: &[String], run: &CheckRun) -> BTreeSet<String> {
    let short = |family: &str| {
        run.incomplete_families.iter().any(|(f, _)| f == family)
            || (run.outcomes.iter())
                .any(|(check, outcome)| check.family() == family && *outcome != Outcome::Pass)
    };
    judged.iter().filter(|f| !short(f)).cloned().collect()
}

impl CacheGate {
    /// Has `during` happen in each later run of a replay's checks, once its tree is leased.
    pub fn during_recheck(&self, during: impl Fn() + Send + 'static) {
        *self.on_recheck.lock().unwrap() = Some(Box::new(during));
    }

    /// Adds the listed checks' inputs before the recheck starts.
    pub(super) fn note_reads_in(&self, checks: &[CheckName], scope: &ActiveReads<'_>) {
        for (name, paths) in &self.checks {
            let check = CheckName::new(*name).unwrap();
            if checks.contains(&check) {
                scope.add_check(paths.iter().copied());
            }
        }
    }

    /// Has `after` happen in each later run of a replay's checks, once they have finished.
    pub fn after_recheck(&self, after: impl Fn() + Send + 'static) {
        *self.on_rechecked.lock().unwrap() = Some(Box::new(after));
    }

    /// Runs the hook of [`CacheGate::during_recheck`]. Returns the checks to run: none of
    /// `checks` once a replay's recheck has been stopped.
    pub(super) fn starting<'a>(
        &self,
        checks: &'a [CheckName],
        options: &RunOptions,
    ) -> &'a [CheckName] {
        if let Some(during) = self.on_recheck.lock().unwrap().as_ref() {
            during();
        }
        if options.verb == "replay" && crate::steps::stop_requested() {
            return &[];
        }
        checks
    }

    /// Runs the whole family, answering each check that passed on the same inputs from that
    /// pass, as the real run does. A `family_only` check reads no file named, so it always runs.
    pub(super) fn family_run(&self, ctx: &Context, path: &Path, family: &str) -> CheckRun {
        self.family_runs.lock().unwrap().push(family.to_owned());
        let of_family = |name: &str| CheckName::new(name).unwrap().family() == family;
        let keys: Vec<ResultKey> = (self.checks.iter())
            .filter(|(name, _)| of_family(name))
            .map(|(name, paths)| key(ctx, path, name, paths))
            .collect();
        let hits = ctx.hub.lookup(&keys).unwrap();
        let mut run = CheckRun::default();
        let mut ran = Vec::new();
        for (key, hit) in keys.into_iter().zip(hits) {
            if hit.is_some_and(|h| h.outcome == Outcome::Pass) {
                run.from_cache += 1;
                run.outcomes.push((key.check.clone(), Outcome::Pass));
                run.passed_keys.push(key);
                continue;
            }
            run.ran += 1;
            ran.push(key.check.to_string());
            self.record_check_outcome(ctx, path, &key, &mut run);
        }
        for name in self.family_only.iter().filter(|name| of_family(name)) {
            run.ran += 1;
            ran.push((*name).to_owned());
            let check = CheckName::new(*name).unwrap();
            let failed = self.failing.lock().unwrap().contains(*name);
            if failed {
                run.failures.push(Failure {
                    check: check.clone(),
                    outcome: Outcome::Fail,
                    at: None,
                    message: None,
                    output: None,
                    reason: None,
                });
            }
            let outcome = if failed { Outcome::Fail } else { Outcome::Pass };
            run.outcomes.push((check, outcome));
        }
        self.family_checks_run.lock().unwrap().push(ran);
        run
    }

    /// Records the result produced by the fake gate for one listed check.
    pub(super) fn record_check_outcome(
        &self,
        ctx: &Context,
        path: &Path,
        key: &ResultKey,
        run: &mut CheckRun,
    ) {
        if self.unbuildable(ctx, path, key.check.as_str()) {
            let errors = self.compile_errors(ctx, path, key.check.as_str());
            let product = key.check.family().to_owned();
            run.build_failures
                .push((product, PathBuf::from("build.log")));
            run.failures.push(Failure {
                check: key.check.clone(),
                outcome: Outcome::Incomplete,
                at: None,
                message: Some(errors.into_iter().collect::<Vec<_>>().join("\n\n")),
                output: None,
                reason: Some(ignite_core::protocol::hub::IncompleteReason::BuildFailed),
            });
            run.outcomes.push((key.check.clone(), Outcome::Incomplete));
        } else if self.incomplete(ctx, path, key.check.as_str()) {
            run.failures.push(Failure {
                check: key.check.clone(),
                outcome: Outcome::Incomplete,
                at: None,
                message: Some(format!("{} has no calibration digest", key.check)),
                output: None,
                reason: None,
            });
            run.outcomes.push((key.check.clone(), Outcome::Incomplete));
        } else if self.fails(ctx, path, key.check.as_str()) {
            run.failures.push(Failure {
                check: key.check.clone(),
                outcome: Outcome::Fail,
                at: Some(format!("{}/src/a.rs:3", path.display())),
                message: Some(
                    self.diagnostic
                        .lock()
                        .unwrap()
                        .clone()
                        .or_else(|| self.diagnostics(ctx, path, &key.check))
                        .unwrap_or_else(|| "left: 1 right: 2".to_owned()),
                ),
                output: None,
                reason: None,
            });
            run.outcomes.push((key.check.clone(), Outcome::Fail));
            run.failed_keys.push(key.clone());
        } else {
            store(ctx, key, Outcome::Pass);
            run.outcomes.push((key.check.clone(), Outcome::Pass));
            run.passed_keys.push(key.clone());
        }
    }

    /// Records incomplete family listings and authoritative listings for `judged` in `run`.
    pub(super) fn record_listings(
        &self,
        judged: &[String],
        incomplete_families: &HashSet<String>,
        run: &mut CheckRun,
    ) {
        let declared = self.declared.lock().unwrap();
        run.declared_families
            .extend(declared.iter().map(|family| (*family).to_owned()));
        for family in judged {
            if incomplete_families.contains(family) {
                run.incomplete_families
                    .push((family.clone(), PathBuf::from("list.log")));
            }
        }
        for (name, _) in &self.checks {
            let check = CheckName::new(*name).unwrap();
            let family = check.family().to_owned();
            if judged.contains(&family)
                && !incomplete_families.contains(&family)
                && !self.cold.contains(&family.as_str())
            {
                run.authoritative_listings
                    .entry(family)
                    .or_default()
                    .insert(check);
            }
        }
    }

    /// Judges only the held `checks` to restore and lists only `retire_families` (plus the
    /// families of `checks`), without running unrelated families.
    pub(super) fn verify_held_run(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        retire_families: &[String],
        reads: Option<&ReadPaths>,
    ) -> CheckRun {
        let mut judged: Vec<String> = Vec::new();
        for check in checks {
            let family = check.family().to_owned();
            if !judged.contains(&family) {
                judged.push(family);
            }
        }
        for family in retire_families {
            if !judged.contains(family) {
                judged.push(family.clone());
            }
        }
        self.judged
            .lock()
            .unwrap()
            .push((tree.path.clone(), judged.clone()));
        let hook = self.hooks.lock().unwrap().pop_front();
        if let Some(hook) = hook {
            hook();
        }
        let _scope = if let Some(reads) = reads {
            if let Some(listing) = self.on_replay_listing.lock().unwrap().pop_front() {
                listing();
            }
            let scope = reads.scope();
            self.note_reads_in(checks, &scope);
            if scope.obsolete(ctx) {
                return CheckRun::default();
            }
            Some(scope)
        } else {
            None
        };
        if let Some(during) = self.on_recheck.lock().unwrap().as_ref() {
            during();
        }
        if crate::steps::stop_requested() {
            self.passes.lock().unwrap().push(Vec::new());
            return CheckRun {
                skipped: u32::try_from(checks.len()).unwrap(),
                ..CheckRun::default()
            };
        }
        let incomplete_families: HashSet<String> = judged
            .iter()
            .filter(|family| self.family_incomplete(ctx, &tree.path, family))
            .cloned()
            .collect();
        let keys: Vec<ResultKey> = self
            .checks
            .iter()
            .filter(|(name, _)| {
                let family = CheckName::new(*name).unwrap().family().to_owned();
                checks.iter().any(|check| check.as_str() == *name)
                    && !incomplete_families.contains(&family)
                    && !self.cold.contains(&family.as_str())
            })
            .map(|(name, paths)| key(ctx, &tree.path, name, paths))
            .collect();
        let hits = ctx.hub.lookup(&keys).unwrap();
        let mut run = CheckRun::default();
        self.record_listings(&judged, &incomplete_families, &mut run);
        let mut ran = Vec::new();
        for (key, hit) in keys.into_iter().zip(hits) {
            if hit.is_some_and(|h| h.outcome == Outcome::Pass) {
                run.from_cache += 1;
                run.outcomes.push((key.check.clone(), Outcome::Pass));
                run.passed_keys.push(key);
                continue;
            }
            run.ran += 1;
            ran.push(key.check.to_string());
            self.record_check_outcome(ctx, &tree.path, &key, &mut run);
        }
        self.passes.lock().unwrap().push(ran);
        for (name, paths) in &self.checks {
            let check = CheckName::new(*name).unwrap();
            if run.passed_keys.iter().any(|key| key.check == check) {
                let any = || Oid::new("0".repeat(40)).unwrap();
                let hashed = paths.iter().map(|path| ((*path).to_owned(), any()));
                run.verified_inputs.insert(
                    check,
                    crate::checks::VerifiedInputs {
                        paths: hashed.collect::<Vec<_>>().into(),
                        comparison_patterns: None,
                    },
                );
            }
        }
        run
    }
}

impl CacheGate {
    /// Whether a gate given `carried` carries `family` over instead of judging it, as the real
    /// gate decides it. A family reads the files its checks name.
    pub(super) fn carries(&self, carried: Option<&Carried>, family: &str) -> bool {
        let reads = |files: &[String]| {
            self.checks.iter().any(|(name, paths)| {
                CheckName::new(*name).unwrap().family() == family
                    && paths.iter().any(|p| files.iter().any(|m| m == p))
            })
        };
        carried.is_some_and(|c| match &c.repatched {
            None => {
                c.families.iter().any(|f| f == family) && !(c.rejudges(family) && reads(&c.moved))
            }
            Some(files) => {
                let builds = self.builds.lock().unwrap().contains(&family);
                let on_replay = builds
                    || c.rejudged
                        .as_ref()
                        .is_some_and(|only| only.iter().any(|f| f == family));
                c.keeps(family, files, on_replay, reads)
            }
        })
    }
}
