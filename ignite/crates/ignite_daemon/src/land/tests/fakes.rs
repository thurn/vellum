//! The fakes the landing tests use: a repository held in memory ([`TestGit`]), a hub whose
//! leases expire by the fake clock ([`LeaseHub`]), build trees in maps ([`TestTrees`]) and a
//! gate that keys each check by its inputs' object IDs and keeps results in the hub's cache
//! ([`CacheGate`]), as the real gate does.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::fakes::FakeClock;
use ignite_core::ids::{CheckName, Commit, Handle, Oid};
use ignite_core::inputs::ChangedPaths;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{CheckFix, ResultKey};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Git, Push, Rebase, Result};

use crate::checks::{Carried, CheckRun, Excused, Failure, GateRun, RunOptions};
use crate::land::both_sides::Sides;
use crate::land::env::{CheckVerdict, GateTree, LandGate};
use crate::land::stale::ReadPaths;
use crate::server::Context;

mod held;
mod hub;
mod results;
mod trees;

use super::repo::denied;
pub use super::repo::{Repo, edits, hex};
pub use hub::LeaseHub;
pub use results::{key, store};
pub use trees::TestTrees;

#[derive(Default)]
pub struct TestGit {
    pub repo: Mutex<Repo>,
    /// The text of each blob a test wants [`Git::read_file`] to answer, such as a committed
    /// `ignite.toml`. The repository itself holds only object IDs.
    pub texts: Mutex<HashMap<Oid, String>>,
    pub push_unreachable: AtomicBool,
    /// Makes the next push reach the remote and then fail as if the connection dropped
    /// before the remote's answer arrived.
    pub push_lands_then_fails: AtomicBool,
    /// Makes every push answer that the tip moved, whatever the tip is.
    pub push_always_rejected: AtomicBool,
    /// Makes every push fail as a hook or a protected branch would refuse it.
    pub push_refused: AtomicBool,
    /// Makes a push to any branch but the integration branch answer that the tip moved.
    pub other_branch_rejected: AtomicBool,
    /// Makes a push or replace of any branch but the integration branch fail as the remote
    /// refuses a Git identity that may not write it, as a cloud container's push to the release
    /// ref is refused with HTTP 403.
    pub other_branch_denied: AtomicBool,
    /// Makes every commit hold the changes of every other, as if each were a rebased copy.
    pub copies_hold: AtomicBool,
    /// Changes another machine lands just before each of the next pushes to the integration
    /// branch, first queued first, so that push is rejected because the tip moved.
    pub landed_before_push: Mutex<VecDeque<Vec<(&'static str, &'static str)>>>,
    /// Run at the next push to a branch other than the integration branch, before it lands.
    pub on_branch_push: Mutex<Option<Hook>>,
}

impl TestGit {
    /// A repository whose root commit holds `files`. Its commits record the time on `clock`,
    /// for `Git::committed_at`, or the epoch without one.
    pub fn with_clock(files: &[(&str, &str)], clock: Option<Arc<FakeClock>>) -> Self {
        let git = TestGit::default();
        let mut repo = git.repo.lock().unwrap();
        repo.clock = clock;
        let root = repo.commit(None, &edits(files));
        repo.history.push(root);
        drop(repo);
        git
    }

    /// Starts a ticket branch in `path` at the tip, with `changes` committed on it.
    pub fn start(&self, path: &Path, changes: &[(&str, &str)]) {
        let mut repo = self.repo.lock().unwrap();
        let tip = repo.tip();
        let changes = edits(changes);
        let head = repo.commit(Some(&tip), &changes);
        repo.base.insert(path.to_path_buf(), tip);
        repo.edits.insert(path.to_path_buf(), changes);
        repo.checked_out.insert(path.to_path_buf(), head);
    }

    /// Starts a branch at the tip with no commit of its own, as one whose change `staging`
    /// already holds is after a rebase.
    pub fn start_empty(&self, path: &Path) {
        let mut repo = self.repo.lock().unwrap();
        let tip = repo.tip();
        repo.base.insert(path.to_path_buf(), tip.clone());
        repo.edits.insert(path.to_path_buf(), BTreeMap::new());
        repo.checked_out.insert(path.to_path_buf(), tip);
    }

    /// Another machine lands `changes` on the integration branch.
    pub fn land_other(&self, changes: &[(&str, &str)]) {
        let mut repo = self.repo.lock().unwrap();
        let tip = repo.tip();
        let commit = repo.commit(Some(&tip), &edits(changes));
        repo.history.push(commit);
    }

    pub fn check_out(&self, path: &Path, at: &Commit) {
        let mut repo = self.repo.lock().unwrap();
        repo.checked_out.insert(path.to_path_buf(), at.clone());
    }

    /// Commits `changes` on the branch checked out in `path`, as a formatter at landing does.
    /// A branch here is one commit on its base, so the new commit holds the branch's earlier
    /// edits as well and replaces that commit as the branch's head.
    pub fn commit_on(&self, path: &Path, changes: &[(&str, &str)]) -> Commit {
        let mut repo = self.repo.lock().unwrap();
        let base = repo.base[path].clone();
        let mut all = repo.edits[path].clone();
        all.extend(edits(changes));
        let head = repo.commit(Some(&base), &all);
        repo.edits.insert(path.to_path_buf(), all);
        repo.checked_out.insert(path.to_path_buf(), head.clone());
        head
    }

    pub fn tip_now(&self) -> Commit {
        self.repo.lock().unwrap().tip()
    }

    pub fn parent_of(&self, commit: &Commit) -> Option<Commit> {
        self.repo.lock().unwrap().parent.get(commit).cloned()
    }

    pub fn pushes(&self) -> Vec<(PathBuf, Commit)> {
        self.repo.lock().unwrap().pushes.clone()
    }
}

impl Git for TestGit {
    fn read_file(&self, commit: &Commit, path: &str) -> Result<Option<String>> {
        let repo = self.repo.lock().unwrap();
        let blob = repo.files.get(commit).and_then(|files| files.get(path));
        let texts = self.texts.lock().unwrap();
        Ok(blob.and_then(|oid| texts.get(oid).cloned()))
    }

    fn object_ids(&self, tree: &Path, paths: &[String]) -> Result<Vec<(String, Oid)>> {
        let repo = self.repo.lock().unwrap();
        let files = &repo.files[&repo.checked_out[tree]];
        // A directory has an ID too, which changes with any file below it, as in git.
        let directory = |path: &str| {
            let prefix = format!("{path}/");
            let below: Vec<_> = (files.iter())
                .filter(|(file, _)| file.starts_with(&prefix))
                .collect();
            (!below.is_empty()).then(|| Oid::new(hex(&format!("{below:?}"))).unwrap())
        };
        Ok(paths
            .iter()
            .filter_map(|p| {
                let oid = files.get(p).cloned().or_else(|| directory(p))?;
                Some((p.clone(), oid))
            })
            .collect())
    }

    fn changed(&self, from: &Commit, to: &Commit) -> Result<Vec<String>> {
        let repo = self.repo.lock().unwrap();
        let (a, b) = (&repo.files[from], &repo.files[to]);
        let mut paths: Vec<String> = a.keys().chain(b.keys()).cloned().collect();
        paths.sort();
        paths.dedup();
        Ok(paths.into_iter().filter(|p| a.get(p) != b.get(p)).collect())
    }

    fn rebase_onto(&self, tree: &Path, tip: &Commit) -> Result<Rebase> {
        let mut repo = self.repo.lock().unwrap();
        if let Some(files) = repo.conflicts.get(tree) {
            return Ok(Rebase::Conflict {
                files: files.clone(),
            });
        }
        let old = repo.base[tree].clone();
        let mut at = tip;
        let mut landed_since = 0;
        while at != &old {
            at = &repo.parent[at];
            landed_since += 1;
        }
        let head = if old == *tip {
            repo.checked_out[tree].clone()
        } else if repo.history.contains(&repo.checked_out[tree]) {
            // The branch's commits are on the integration branch already, so the rebase
            // fast-forwards it to the tip and leaves nothing to land, as git does.
            tip.clone()
        } else {
            let changes = repo.edits[tree].clone();
            repo.commit(Some(tip), &changes)
        };
        repo.base.insert(tree.to_path_buf(), tip.clone());
        repo.checked_out.insert(tree.to_path_buf(), head.clone());
        Ok(Rebase::Clean {
            onto: tip.clone(),
            head,
            landed_since,
        })
    }

    fn push(&self, tree: &Path, commit: &Commit, branch: &str) -> Result<Push> {
        if branch != "staging" {
            let hook = self.on_branch_push.lock().unwrap().take();
            if let Some(hook) = hook {
                hook();
            }
            if self.other_branch_denied.load(Ordering::SeqCst) {
                return Err(denied(branch));
            }
            if self.other_branch_rejected.load(Ordering::SeqCst) {
                return Ok(Push::Rejected {
                    reason: "[rejected] (non-fast-forward)".to_owned(),
                });
            }
            let mut repo = self.repo.lock().unwrap();
            repo.branch_pushes.push((branch.to_owned(), commit.clone()));
            return Ok(Push::Pushed {
                commit: commit.clone(),
            });
        }
        if self.push_unreachable.load(Ordering::SeqCst) {
            return Err(Error::Unreachable("remote down".to_owned()));
        }
        if self.push_refused.load(Ordering::SeqCst) {
            return Err(Error::Conflict(
                "the remote refused the push to staging: [remote rejected] (hook declined)"
                    .to_owned(),
            ));
        }
        let before = self.landed_before_push.lock().unwrap().pop_front();
        if let Some(changes) = before {
            self.land_other(&changes);
        }
        let mut repo = self.repo.lock().unwrap();
        if self.push_always_rejected.load(Ordering::SeqCst)
            || repo.parent.get(commit) != Some(&repo.tip())
        {
            return Ok(Push::Rejected {
                reason: "[rejected] (fetch first)".to_owned(),
            });
        }
        repo.history.push(commit.clone());
        repo.pushes.push((tree.to_path_buf(), commit.clone()));
        if self.push_lands_then_fails.swap(false, Ordering::SeqCst) {
            return Err(Error::Unreachable("connection reset".to_owned()));
        }
        Ok(Push::Pushed {
            commit: commit.clone(),
        })
    }

    fn push_expected(
        &self,
        _tree: &Path,
        commit: &Commit,
        branch: &str,
        expected: &Commit,
    ) -> Result<Push> {
        if let Some(hook) = self.on_branch_push.lock().unwrap().take() {
            hook();
        }
        let mut repo = self.repo.lock().unwrap();
        if repo.other_tips.get(branch) != Some(expected)
            || repo.parent.get(commit) != Some(expected)
        {
            return Ok(Push::Rejected {
                reason: "the remote moved".into(),
            });
        }
        repo.branch_pushes.push((branch.into(), commit.clone()));
        repo.other_tips.insert(branch.into(), commit.clone());
        if self.push_lands_then_fails.swap(false, Ordering::SeqCst) {
            return Err(Error::Unreachable("connection reset".into()));
        }
        Ok(Push::Pushed {
            commit: commit.clone(),
        })
    }

    fn tip(&self, branch: &str) -> Result<Commit> {
        let held = self.repo.lock().unwrap().other_tips.get(branch).cloned();
        Ok(held.unwrap_or_else(|| self.tip_now()))
    }

    fn is_ancestor(&self, ancestor: &Commit, descendant: &Commit) -> Result<bool> {
        // The integration branch is linear, so order in its history is ancestry.
        let repo = self.repo.lock().unwrap();
        let position = |c: &Commit| repo.history.iter().position(|h| h == c);
        Ok(matches!(
            (position(ancestor), position(descendant)),
            (Some(a), Some(d)) if a <= d
        ))
    }

    fn holds_changes(&self, history: &Commit, version: &Commit, _path: &str) -> Result<bool> {
        Ok(self.copies_hold.load(Ordering::SeqCst) || self.is_ancestor(version, history)?)
    }

    fn replace(
        &self,
        _tree: &Path,
        commit: &Commit,
        branch: &str,
        expected: &Commit,
    ) -> Result<Push> {
        if self.other_branch_denied.load(Ordering::SeqCst) {
            return Err(denied(branch));
        }
        let mut repo = self.repo.lock().unwrap();
        repo.replaces
            .push((branch.to_owned(), commit.clone(), expected.clone()));
        Ok(Push::Pushed {
            commit: commit.clone(),
        })
    }

    fn replay(&self, _repo: &Path, head: &Commit, tip: &Commit) -> Result<Rebase> {
        Ok(self.repo.lock().unwrap().replay(head, tip))
    }

    fn repatched(
        &self,
        _repo: &Path,
        before: (&Commit, &Commit),
        after: (&Commit, &Commit),
    ) -> Result<Vec<String>> {
        Ok(self.repo.lock().unwrap().repatched(before, after))
    }

    fn merge_base(&self, _repo: &Path, a: &Commit, b: &Commit) -> Result<Commit> {
        Ok(self.repo.lock().unwrap().merge_base(a, b))
    }

    fn committed_at(&self, _repo: &Path, commit: &Commit) -> Result<Timestamp> {
        let repo = self.repo.lock().unwrap();
        let at = repo.committed.get(commit).copied();
        at.ok_or_else(|| Error::NotFound(commit.to_string()))
    }

    fn tree_id(&self, tree: &Path) -> Result<String> {
        Ok(self.repo.lock().unwrap().tree_id(tree))
    }
}

pub type Hook = Box<dyn FnOnce() + Send>;

/// What happens during each run it is called in.
pub type During = Box<dyn Fn() + Send>;

/// A check whose build fails where every file holds its text: check, then (path, text).
pub type Unbuildable = (&'static str, Vec<(&'static str, &'static str)>);

/// A gate over fixed checks, each reading the files named. A check whose inputs' object IDs
/// have a cached pass is a hit; any other runs, passing unless it is in `failing`.
#[derive(Default)]
pub struct CacheGate {
    pub checks: Vec<(&'static str, Vec<&'static str>)>,
    pub failing: Mutex<HashSet<String>>,
    pub displaced: Mutex<Vec<CheckName>>,
    /// The checks each pass ran, in order.
    pub passes: Mutex<Vec<Vec<String>>>,
    /// Run at the start of each pass, first queued first: what other landings do meanwhile.
    pub hooks: Mutex<VecDeque<Hook>>,
    /// Checks that only `run_family` knows: the gate's own run does not include them.
    pub family_only: Vec<&'static str>,
    /// The families `run_family` was asked to run.
    pub family_runs: Mutex<Vec<String>>,
    /// The families each gate judged, in order, and the tree it ran in.
    pub judged: Mutex<Vec<(PathBuf, Vec<String>)>>,
    /// Checks the gate leaves to tip verification instead of running them.
    pub left: Vec<&'static str>,
    /// Families the gate does not list, as if that needed a product the tree never built.
    pub cold: Vec<&'static str>,
    /// The families every pass reports the tree's manifests declare; empty for none read.
    pub declared: Mutex<Vec<&'static str>>,
    /// Families whose gate lists only the files the change edits.
    pub edited_only: Mutex<Vec<&'static str>>,
    /// Run at the next `run_family`, before it runs.
    pub on_family: Mutex<Option<Hook>>,
    /// Checks that fail in a tree where a file holds the given text: check, path, text.
    pub broken_by: Mutex<Vec<(&'static str, &'static str, &'static str)>>,
    /// Checks that return `Outcome::Incomplete` in a tree where a file holds the given text.
    pub incomplete_by: Mutex<Vec<(&'static str, &'static str, &'static str)>>,
    /// Checks absent from the listing in a tree where a file holds the given text (removed).
    pub absent_by: Mutex<Vec<(&'static str, &'static str, &'static str)>>,
    /// Families whose listing is incomplete in a tree where a file holds the given text.
    pub incomplete_family_by: Mutex<Vec<(&'static str, &'static str, &'static str)>>,
    /// The checks each `run_checks` ran, not answered from the cache, with the tree it ran in.
    pub checks_runs: Mutex<Vec<(PathBuf, Vec<String>)>>,
    pub on_historical_check: Mutex<Option<Hook>>,
    /// Run during each run of checks on a replay or its base (see [`CacheGate::during_recheck`]).
    pub on_recheck: Mutex<Option<During>>,
    /// The fixes the hub recorded, which `fixes` answers for each check by name.
    pub fixes: Mutex<Vec<CheckFix>>,
    /// Checks whose own file the change edits, which run unless they are left to the replay.
    pub edited: Mutex<Vec<&'static str>>,
    /// Families declared `builds = true`, which `build_families` answers.
    pub builds: Mutex<Vec<&'static str>>,
    /// Families with checks that every change names for its replay, which
    /// `replayed_gate_families` answers.
    pub replayed: Mutex<Vec<&'static str>>,
    /// Checks whose build fails in a tree where every one of the files holds its text, as two
    /// changes that each compile alone fail to compile together: check, then (path, text).
    pub unbuildable_with: Mutex<Vec<Unbuildable>>,
    /// When every landing's handle began, if the test says.
    pub handle_began: Mutex<Option<Timestamp>>,
}

impl CacheGate {
    /// Has `during` happen in each later run of a replay's checks, once its tree is leased.
    pub fn during_recheck(&self, during: impl Fn() + Send + 'static) {
        *self.on_recheck.lock().unwrap() = Some(Box::new(during));
    }
}

impl LandGate for CacheGate {
    fn run_family(
        &self,
        _ctx: &Context,
        _tree: &GateTree,
        family: &str,
        _options: &RunOptions,
    ) -> CheckRun {
        let hook = self.on_family.lock().unwrap().take();
        if let Some(hook) = hook {
            hook();
        }
        self.family_run(family)
    }

    /// Each check's family is the part of its name before the colon; every family is in scope.
    /// A family `carried` names, whose checks read none of its moved files or which it does not
    /// judge again (see [`Carried::rejudges`]), is carried over.
    /// A check with an open regression is left out as known to fail unless the landing's own
    /// ticket holds it, switched off or not, as the real gate does.
    #[allow(clippy::too_many_lines)] // The whole of a gate, stage by stage.
    fn run(
        &self,
        ctx: &Context,
        tree: &GateTree,
        options: &RunOptions,
        carried: Option<&Carried>,
        excused: &Excused,
    ) -> GateRun {
        let mut scoped: Vec<String> = Vec::new();
        for (name, _) in &self.checks {
            let family = CheckName::new(*name).unwrap().family().to_owned();
            if !scoped.contains(&family) {
                scoped.push(family);
            }
        }
        let (carried, judged): (Vec<String>, Vec<String>) = scoped
            .iter()
            .cloned()
            .partition(|f| self.carries(carried, f));
        if judged.is_empty() && !carried.is_empty() {
            return GateRun {
                scoped,
                carried,
                ..GateRun::default()
            };
        }
        self.judged
            .lock()
            .unwrap()
            .push((tree.path.clone(), judged.clone()));
        let hook = self.hooks.lock().unwrap().pop_front();
        if let Some(hook) = hook {
            hook();
        }
        // A stopped gate starts no check, as the real gate starts no command once the landing
        // is asked to stop.
        if crate::steps::stop_requested() {
            self.passes.lock().unwrap().push(Vec::new());
            return GateRun {
                run: CheckRun {
                    skipped: u32::try_from(self.checks.len()).unwrap(),
                    ..CheckRun::default()
                },
                scoped,
                carried,
                ..GateRun::default()
            };
        }
        let (own, others): (Vec<_>, Vec<_>) = (ctx.hub.open_regressions().unwrap_or_default())
            .into_iter()
            .partition(|regression| options.ticket.as_ref() == Some(&regression.ticket));
        let left = |check: &CheckName| {
            excused
                .get(check)
                .is_some_and(|t| options.ticket.as_ref() == Some(t))
                && !own.iter().any(|regression| regression.check == *check)
        };
        let mut known = excused.clone();
        known.extend(others.into_iter().map(|open| (open.check, open.ticket)));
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
                judged.contains(&family)
                    && !incomplete_families.contains(&family)
                    && (!known.contains_key(&CheckName::new(*name).unwrap())
                        || (self.edited.lock().unwrap().contains(name)
                            && !left(&CheckName::new(*name).unwrap())))
                    && !self.left.contains(name)
                    && !self.cold.contains(&family.as_str())
            })
            .map(|(name, paths)| key(ctx, &tree.path, name, paths))
            .collect();
        let hits = ctx.hub.lookup(&keys).unwrap();
        let mut run = CheckRun::default();
        self.record_listings(&judged, &incomplete_families, &mut run);
        let edited_only = self.edited_only.lock().unwrap();
        run.authoritative_listings
            .retain(|family, _| !edited_only.contains(&family.as_str()));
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
        let mut gated = GateRun {
            finished: super::fakes::held::finished(&judged, &run),
            run,
            scoped,
            carried,
            known_failing: known.into_iter().collect(),
            displaced_catches: self.displaced.lock().unwrap().clone(),
            ..GateRun::default()
        };
        self.leave(&judged, &mut gated);
        gated
    }

    fn verify_held(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        retire_families: &[String],
        options: &RunOptions,
    ) -> CheckRun {
        self.verify_held_run(ctx, tree, checks, retire_families, options)
    }

    fn edits(&self, check: &CheckName, _changed: &ChangedPaths) -> bool {
        self.edited.lock().unwrap().contains(&check.as_str())
    }

    fn fixes(&self, check: &CheckName) -> Vec<CheckFix> {
        let fixes = self.fixes.lock().unwrap();
        fixes
            .iter()
            .filter(|fix| fix.check == *check)
            .cloned()
            .collect()
    }

    fn run_checks_and_families(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        families: &[String],
        both: Option<&Sides>,
        options: &RunOptions,
    ) -> Vec<CheckVerdict> {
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
        self.run_checks(ctx, tree, &named, options)
    }

    fn run_replay(
        &self,
        ctx: &Context,
        tree: &GateTree,
        checks: &[CheckName],
        families: &[String],
        sides: &Sides,
        options: &RunOptions,
        reads: &ReadPaths,
    ) -> Vec<CheckVerdict> {
        self.note_reads(checks, families, reads);
        self.run_checks_and_families(ctx, tree, checks, families, Some(sides), options)
    }

    fn replayed_gate_families(&self, _changed: &[String]) -> Vec<String> {
        let replayed = self.replayed.lock().unwrap();
        replayed.iter().map(|family| (*family).to_owned()).collect()
    }

    /// Each family needs one product, `<family>-build`, as `build_families` says.
    fn family_products(&self, families: &[String]) -> Vec<String> {
        let mut products: Vec<String> = families.iter().map(|f| format!("{f}-build")).collect();
        products.sort();
        products.dedup();
        products
    }

    fn began(&self, _handle: &Handle) -> Option<Timestamp> {
        *self.handle_began.lock().unwrap()
    }

    fn build_families(&self) -> BTreeMap<String, Vec<String>> {
        self.builds
            .lock()
            .unwrap()
            .iter()
            .map(|family| ((*family).to_owned(), vec![format!("{family}-build")]))
            .collect()
    }

    /// Answers each check from a cached result for its key in `tree`, or runs it and caches
    /// what it did.
    fn run_checks(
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
        let checks = self.starting(checks, options);
        let mut verdicts = Vec::new();
        let mut ran = Vec::new();
        for (name, paths) in &self.checks {
            if !checks.iter().any(|c| c.as_str() == *name) || self.absent(ctx, &tree.path, name) {
                continue;
            }
            let key = key(ctx, &tree.path, name, paths);
            if self.unbuildable(ctx, &tree.path, name) {
                ran.push((*name).to_owned());
                verdicts.push(CheckVerdict {
                    check: key.check.clone(),
                    outcome: Outcome::Incomplete,
                    failed_key: None,
                    platform: None,
                    inputs: paths.iter().map(|path| (*path).to_owned()).collect(),
                    output: format!("{name} does not compile at {}", tree.path.display()),
                    build_failed: true,
                    seen_at: None,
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
            verdicts.push(CheckVerdict {
                check: key.check.clone(),
                outcome,
                failed_key: (outcome == Outcome::Fail).then_some(key),
                platform: None,
                inputs: paths.iter().map(|path| (*path).to_owned()).collect(),
                output: format!("{name} at {}", tree.path.display()),
                build_failed: false,
                seen_at: None,
            });
        }
        self.checks_runs
            .lock()
            .unwrap()
            .push((tree.path.clone(), ran));
        verdicts
    }
}

impl CacheGate {
    /// Evaluates one check in `path` and records its outcome (and failure, if any) in `run`.
    fn record_check_outcome(
        &self,
        ctx: &Context,
        path: &Path,
        key: &ResultKey,
        run: &mut CheckRun,
    ) {
        if self.incomplete(ctx, path, key.check.as_str()) {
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
                message: Some("left: 1 right: 2".to_owned()),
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

    /// Whether `name` fails in the gate's run in the tree at `path`: it is in `failing`, or
    /// [`CacheGate::broken`].
    fn fails(&self, ctx: &Context, path: &Path, name: &str) -> bool {
        self.failing.lock().unwrap().contains(name) || self.broken(ctx, path, name)
    }

    /// Whether a file `broken_by` names for `name` holds the text given in the tree at `path`.
    /// Only this decides `run_checks`, which the landing runs at the tip: a check in `failing`
    /// is one the change breaks, so it passes there.
    fn broken(&self, ctx: &Context, path: &Path, name: &str) -> bool {
        Self::matches_file(&self.broken_by, ctx, path, name)
    }

    /// Whether every file an `unbuildable_with` rule for `name` names holds its text in the
    /// tree at `path`.
    fn unbuildable(&self, ctx: &Context, path: &Path, name: &str) -> bool {
        let rules = self.unbuildable_with.lock().unwrap();
        rules.iter().any(|(check, files)| {
            *check == name
                && files.iter().all(|(file, text)| {
                    ctx.git
                        .object_ids(path, &[(*file).to_owned()])
                        .unwrap()
                        .iter()
                        .any(|(_, oid)| oid.as_str() == hex(text))
                })
        })
    }

    fn incomplete(&self, ctx: &Context, path: &Path, name: &str) -> bool {
        Self::matches_file(&self.incomplete_by, ctx, path, name)
    }

    fn absent(&self, ctx: &Context, path: &Path, name: &str) -> bool {
        Self::matches_file(&self.absent_by, ctx, path, name)
    }

    fn family_incomplete(&self, ctx: &Context, path: &Path, family: &str) -> bool {
        Self::matches_file(&self.incomplete_family_by, ctx, path, family)
    }

    fn matches_file(
        rules: &Mutex<Vec<(&'static str, &'static str, &'static str)>>,
        ctx: &Context,
        path: &Path,
        target: &str,
    ) -> bool {
        rules.lock().unwrap().iter().any(|(name, file, text)| {
            *name == target
                && (ctx
                    .git
                    .object_ids(path, &[(*file).to_owned()])
                    .unwrap()
                    .iter()
                    .any(|(_, oid)| oid.as_str() == hex(text))
                    // A tree on disk, as a landing over real git has, holds the text itself.
                    || std::fs::read_to_string(path.join(file)).is_ok_and(|held| held == *text))
        })
    }

    /// Records the checks in `left` and the families in `cold` among `judged` as left to tip
    /// verification.
    fn leave(&self, judged: &[String], gated: &mut GateRun) {
        for name in &self.left {
            let family = CheckName::new(*name).unwrap().family().to_owned();
            if judged.contains(&family) {
                *gated.left_by_family.entry(family).or_insert(0) += 1;
                gated.left += 1;
            }
        }
        gated.run.cold_families = self
            .cold
            .iter()
            .filter(|family| judged.iter().any(|f| f == *family))
            .map(|family| (*family).to_owned())
            .collect();
    }

    /// A pass of one family's checks, which fails the ones in `failing`.
    fn family_run(&self, family: &str) -> CheckRun {
        self.family_runs.lock().unwrap().push(family.to_owned());
        let mut run = CheckRun::default();
        let names = self
            .checks
            .iter()
            .map(|(name, _)| name)
            .chain(&self.family_only);
        for name in names {
            let check = CheckName::new(*name).unwrap();
            if check.family() != family {
                continue;
            }
            run.ran += 1;
            if self.failing.lock().unwrap().contains(*name) {
                run.failures.push(Failure {
                    check: check.clone(),
                    outcome: Outcome::Fail,
                    at: None,
                    message: None,
                    output: None,
                    reason: None,
                });
                run.outcomes.push((check, Outcome::Fail));
            } else {
                run.outcomes.push((check, Outcome::Pass));
            }
        }
        run
    }
}
