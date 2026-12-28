//! [`FakeGit`], the in-memory repository of [`super`]'s fakes.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::ids::{Commit, Oid};
use crate::refname;
use crate::time::Timestamp;
use crate::traits::{Error, Git, LineChanges, Push, Rebase, Result, RevertOutcome};

use super::lock;

#[derive(Clone, Copy)]
enum Update<'a> {
    Push,
    Advance(&'a Commit),
    Replace(Option<&'a Commit>),
}

/// A repository held in maps: object IDs by path, changed paths by commit pair, branch tips.
#[derive(Debug, Default)]
pub struct FakeGit {
    working: Mutex<BTreeMap<String, String>>,
    objects: Mutex<BTreeMap<String, Oid>>,
    objects_at: Mutex<HashMap<Commit, BTreeMap<String, Oid>>>,
    changes: Mutex<HashMap<(Commit, Commit), Vec<String>>>,
    commit_paths: Mutex<HashMap<Commit, Vec<String>>>,
    tips: Mutex<HashMap<String, Commit>>,
    rebase: Mutex<Option<Rebase>>,
    pushes: Mutex<Vec<(PathBuf, Commit, String)>>,
    rejection: Mutex<Option<String>>,
    /// Pairs `(ancestor, descendant)` that are not related; every other pair is.
    unrelated: Mutex<HashSet<(Commit, Commit)>>,
    /// Pairs `(history, version)` where `history` holds `version`'s changes without holding
    /// `version` itself, as a rebased copy does.
    holding: Mutex<HashSet<(Commit, Commit)>>,
    /// How many times `object_ids` was called.
    object_id_calls: std::sync::atomic::AtomicUsize,
    /// Local refs by full name, as `set_local_ref` left them.
    refs: Mutex<HashMap<String, Commit>>,
    /// The next results of `replay`, first queued first.
    replays: Mutex<VecDeque<Rebase>>,
    selected: Mutex<HashMap<(Commit, Vec<Commit>), Rebase>>,
    merges: Mutex<HashMap<(Commit, Commit, Commit), Commit>>,
    /// The next results of `revert`, first queued first.
    reverts: Mutex<VecDeque<RevertOutcome>>,
    /// The next results of `merge_base`, first queued first.
    merge_bases: Mutex<VecDeque<Commit>>,
    /// Each commit's date for `committed_at`; a commit not here was made at the epoch.
    dates: Mutex<HashMap<Commit, Timestamp>>,
    /// Each tree's ID for `tree_id`, by the tree's path.
    tree_ids: Mutex<HashMap<PathBuf, String>>,
    /// Each commit's subject for `subject`; a commit not here has the subject `change <sha>`.
    subjects: Mutex<HashMap<Commit, String>>,
    /// The lines each run of commits changed, for `line_changes`; a run not here changed none.
    line_changes: Mutex<HashMap<Vec<Commit>, LineChanges>>,
    /// The words the parent of each commit holds, for `words_before`; a commit not here has a
    /// parent that holds none of the words asked about.
    words_before: Mutex<HashMap<Commit, BTreeSet<String>>>,
    /// File contents by `(commit, path)` for `read_file`.
    files: Mutex<HashMap<(Commit, String), String>>,
    /// The patch IDs of each head's commits beyond any base, for `patch_ids`; a head not here
    /// has none.
    patch_ids: Mutex<HashMap<Commit, BTreeSet<String>>>,
}

impl FakeGit {
    /// Gives `head`'s commits beyond any base the patch IDs `ids`, for `patch_ids`.
    pub fn set_patch_ids(&self, head: &Commit, ids: &[&str]) {
        lock(&self.patch_ids).insert(
            head.clone(),
            ids.iter().map(|id| (*id).to_owned()).collect(),
        );
    }

    /// Makes every later push come back rejected for `reason`, as a push that is not a
    /// fast-forward does. `None` accepts pushes again.
    pub fn reject_pushes(&self, reason: Option<&str>) {
        *lock(&self.rejection) = reason.map(str::to_owned);
    }

    pub fn set_worktree_file(&self, path: &str, text: &str) {
        lock(&self.working).insert(path.to_owned(), text.to_owned());
    }

    pub fn set_object(&self, path: &str, oid: Oid) {
        lock(&self.objects).insert(path.to_owned(), oid);
    }

    pub fn set_object_at(&self, commit: &Commit, path: &str, oid: Oid) {
        lock(&self.objects_at)
            .entry(commit.clone())
            .or_default()
            .insert(path.to_owned(), oid);
    }

    pub fn set_changed(&self, from: &Commit, to: &Commit, paths: &[&str]) {
        let paths = paths.iter().map(|p| (*p).to_owned()).collect();
        lock(&self.changes).insert((from.clone(), to.clone()), paths);
    }

    pub fn set_commit_paths(&self, commit: &Commit, paths: &[&str]) {
        let paths = paths.iter().map(|path| (*path).to_owned()).collect();
        lock(&self.commit_paths).insert(commit.clone(), paths);
    }

    pub fn set_tip(&self, branch: &str, commit: Commit) {
        lock(&self.tips).insert(refname::remote_ref(branch), commit);
    }

    pub fn set_file(&self, commit: &Commit, path: &str, text: &str) {
        lock(&self.files).insert((commit.clone(), path.to_owned()), text.to_owned());
    }

    /// Makes `ancestor` not an ancestor of `descendant`. By default every commit is an
    /// ancestor of every other, as on a branch that only moves forward.
    pub fn set_not_ancestor(&self, ancestor: &Commit, descendant: &Commit) {
        lock(&self.unrelated).insert((ancestor.clone(), descendant.clone()));
    }

    /// Makes `history` hold the changes of `version` though `version` is not its ancestor, as
    /// the rebased copy of a commit does.
    pub fn set_holds(&self, history: &Commit, version: &Commit) {
        lock(&self.holding).insert((history.clone(), version.clone()));
    }

    /// The next rebase's result; by default a rebase is clean onto the tip given.
    pub fn script_rebase(&self, result: Rebase) {
        *lock(&self.rebase) = Some(result);
    }

    /// Queues the result of a later `replay`; with none queued, a replay is clean onto the tip
    /// given, as a rebase is.
    pub fn script_replay(&self, result: Rebase) {
        lock(&self.replays).push_back(result);
    }

    /// Sets the result for these patches in this order on this tip.
    pub fn set_replay_selected(&self, tip: &Commit, commits: &[Commit], result: Rebase) {
        lock(&self.selected).insert((tip.clone(), commits.to_vec()), result);
    }

    /// Gives a merge of these ordered parents and this validated tree its commit ID.
    pub fn set_reconciliation(
        &self,
        first: &Commit,
        second: &Commit,
        validated: &Commit,
        result: Commit,
    ) {
        lock(&self.merges).insert((first.clone(), second.clone(), validated.clone()), result);
    }

    /// Queues the result of a later `revert`; with none queued, a revert is clean and its
    /// commit is the tip given.
    pub fn script_revert(&self, result: RevertOutcome) {
        lock(&self.reverts).push_back(result);
    }

    /// Queues the answer of a later `merge_base`; with none queued, the merge base is the
    /// second commit, as for a tree based on the tip.
    pub fn script_merge_base(&self, base: Commit) {
        lock(&self.merge_bases).push_back(base);
    }

    /// Sets the subject `subject` gives for `commit`.
    pub fn set_subject(&self, commit: &Commit, subject: &str) {
        lock(&self.subjects).insert(commit.clone(), subject.to_owned());
    }

    /// Sets the lines `line_changes` gives for `commits`, oldest first.
    pub fn set_line_changes(&self, commits: &[Commit], added: &[&str], removed: &[&str]) {
        let lines = |lines: &[&str]| lines.iter().map(|l| (*l).to_owned()).collect();
        lock(&self.line_changes).insert(
            commits.to_vec(),
            LineChanges {
                added: lines(added),
                removed: lines(removed),
            },
        );
    }

    /// Sets the words the parent of `commit` holds, for `words_before`.
    pub fn set_words_before(&self, commit: &Commit, words: &[&str]) {
        let words = words.iter().map(|w| (*w).to_owned()).collect();
        lock(&self.words_before).insert(commit.clone(), words);
    }

    /// Sets the date `committed_at` gives for `commit`.
    pub fn set_committed_at(&self, commit: &Commit, at: Timestamp) {
        lock(&self.dates).insert(commit.clone(), at);
    }

    /// Sets the ID `tree_id` gives for the tree at `tree`; a tree not set has an ID made from
    /// its path.
    pub fn set_tree_id(&self, tree: &Path, id: &str) {
        lock(&self.tree_ids).insert(tree.to_path_buf(), id.to_owned());
    }

    /// How many times `object_ids` has been called, each of which reads the whole tree.
    pub fn object_id_calls(&self) -> usize {
        self.object_id_calls
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    fn update(
        &self,
        tree: &Path,
        commit: &Commit,
        branch: &str,
        update: Update<'_>,
    ) -> Result<Push> {
        if let Some(reason) = lock(&self.rejection).clone() {
            return Ok(Push::Rejected { reason });
        }
        let name = refname::remote_ref(branch);
        // Keep comparison and replacement under the same lock, as on the remote.
        let mut tips = lock(&self.tips);
        let current = tips.get(&name);
        let stale = match update {
            Update::Push => false,
            Update::Advance(expected) => current != Some(expected),
            Update::Replace(expected) => current != expected,
        };
        if stale {
            return Ok(Push::Rejected {
                reason: "[rejected] (stale info)".to_owned(),
            });
        }
        if !matches!(update, Update::Replace(_))
            && let Some(old) = current
            && !self.is_ancestor(old, commit)?
        {
            return Ok(Push::Rejected {
                reason: "[rejected] (non-fast-forward)".to_owned(),
            });
        }
        lock(&self.pushes).push((tree.to_path_buf(), commit.clone(), branch.to_owned()));
        tips.insert(name, commit.clone());
        Ok(Push::Pushed {
            commit: commit.clone(),
        })
    }

    /// Every successful push so far: tree, commit and branch.
    pub fn pushes(&self) -> Vec<(PathBuf, Commit, String)> {
        lock(&self.pushes).clone()
    }
}

impl Git for FakeGit {
    fn local_ref(&self, name: &str) -> Result<Option<Commit>> {
        Ok(lock(&self.refs).get(name).cloned())
    }

    fn read_file(&self, commit: &Commit, path: &str) -> Result<Option<String>> {
        Ok(lock(&self.files)
            .get(&(commit.clone(), path.to_owned()))
            .cloned())
    }

    fn set_local_ref(&self, _tree: &Path, name: &str, commit: &Commit) -> Result<()> {
        lock(&self.refs).insert(name.to_owned(), commit.clone());
        Ok(())
    }

    fn object_ids(&self, _tree: &Path, paths: &[String]) -> Result<Vec<(String, Oid)>> {
        self.object_id_calls
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let objects = lock(&self.objects);
        paths
            .iter()
            .map(|path| match objects.get(path) {
                Some(oid) => Ok((path.clone(), oid.clone())),
                None => Err(Error::NotFound(path.clone())),
            })
            .collect()
    }

    fn worktree_file(&self, _: &Path, path: &str) -> Result<Option<String>> {
        Ok(lock(&self.working).get(path).cloned())
    }

    fn object_ids_at(
        &self,
        _tree: &Path,
        commit: &Commit,
        paths: &[String],
    ) -> Result<Vec<(String, Oid)>> {
        let by_commit = lock(&self.objects_at);
        let Some(overrides) = by_commit.get(commit) else {
            return Err(Error::NotFound(commit.to_string()));
        };
        let objects = lock(&self.objects);
        Ok(paths
            .iter()
            .filter_map(|path| {
                overrides
                    .get(path)
                    .or_else(|| objects.get(path))
                    .map(|oid| (path.clone(), oid.clone()))
            })
            .collect())
    }

    fn changed(&self, from: &Commit, to: &Commit) -> Result<Vec<String>> {
        Ok(lock(&self.changes)
            .get(&(from.clone(), to.clone()))
            .cloned()
            .unwrap_or_default())
    }

    fn commit_paths(&self, commit: &Commit) -> Result<Vec<String>> {
        lock(&self.commit_paths)
            .get(commit)
            .cloned()
            .ok_or_else(|| Error::NotFound(commit.to_string()))
    }

    fn rebase_onto(&self, _tree: &Path, tip: &Commit) -> Result<Rebase> {
        Ok(lock(&self.rebase).take().unwrap_or_else(|| Rebase::Clean {
            onto: tip.clone(),
            head: tip.clone(),
            landed_since: 0,
        }))
    }

    fn push(&self, tree: &Path, commit: &Commit, branch: &str) -> Result<Push> {
        self.update(tree, commit, branch, Update::Push)
    }

    fn tip(&self, branch: &str) -> Result<Commit> {
        lock(&self.tips)
            .get(&refname::remote_ref(branch))
            .cloned()
            .ok_or_else(|| Error::NotFound(branch.to_owned()))
    }

    fn is_ancestor(&self, ancestor: &Commit, descendant: &Commit) -> Result<bool> {
        Ok(!lock(&self.unrelated).contains(&(ancestor.clone(), descendant.clone())))
    }

    fn patch_ids(&self, _base: &Commit, head: &Commit) -> Result<BTreeSet<String>> {
        Ok(lock(&self.patch_ids).get(head).cloned().unwrap_or_default())
    }

    fn holds_changes(&self, history: &Commit, version: &Commit, _path: &str) -> Result<bool> {
        Ok(self.is_ancestor(version, history)?
            || lock(&self.holding).contains(&(history.clone(), version.clone())))
    }

    fn replace(
        &self,
        tree: &Path,
        commit: &Commit,
        branch: &str,
        expected: &Commit,
    ) -> Result<Push> {
        self.update(tree, commit, branch, Update::Replace(Some(expected)))
    }

    fn replace_observed(
        &self,
        tree: &Path,
        commit: &Commit,
        name: &str,
        expected: Option<&Commit>,
    ) -> Result<Push> {
        if refname::is_branch(name) {
            return Err(Error::Invalid(format!("expected a custom ref, got {name}")));
        }
        self.update(tree, commit, name, Update::Replace(expected))
    }

    fn push_expected(
        &self,
        tree: &Path,
        commit: &Commit,
        branch: &str,
        expected: &Commit,
    ) -> Result<Push> {
        self.update(tree, commit, branch, Update::Advance(expected))
    }

    fn replay(&self, _repo: &Path, _head: &Commit, tip: &Commit) -> Result<Rebase> {
        Ok(lock(&self.replays)
            .pop_front()
            .unwrap_or_else(|| Rebase::Clean {
                onto: tip.clone(),
                head: tip.clone(),
                landed_since: 0,
            }))
    }

    fn replay_selected(&self, _repo: &Path, tip: &Commit, commits: &[Commit]) -> Result<Rebase> {
        lock(&self.selected)
            .get(&(tip.clone(), commits.to_vec()))
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("no selected replay on {tip} for {commits:?}")))
    }

    fn replay_range(
        &self,
        repo: &Path,
        tip: &Commit,
        _base: &Commit,
        commits: &[Commit],
    ) -> Result<Rebase> {
        self.replay_selected(repo, tip, commits)
    }

    fn reconcile(
        &self,
        _repo: &Path,
        first: &Commit,
        second: &Commit,
        validated: &Commit,
        _message: &str,
    ) -> Result<Commit> {
        if first == second {
            return Err(Error::Invalid(
                "reconciliation needs distinct parents".into(),
            ));
        }
        lock(&self.merges)
            .get(&(first.clone(), second.clone(), validated.clone()))
            .cloned()
            .ok_or_else(|| {
                Error::NotFound(format!(
                    "no merge of {first} and {second} with tree of {validated}"
                ))
            })
    }

    fn revert(
        &self,
        _repo: &Path,
        tip: &Commit,
        _commits: &[Commit],
        _message: &str,
    ) -> Result<RevertOutcome> {
        Ok(lock(&self.reverts)
            .pop_front()
            .unwrap_or_else(|| RevertOutcome::Clean {
                commit: tip.clone(),
            }))
    }

    fn subject(&self, _repo: &Path, commit: &Commit) -> Result<String> {
        Ok(lock(&self.subjects)
            .get(commit)
            .cloned()
            .unwrap_or_else(|| format!("change {commit}")))
    }

    fn line_changes(&self, _repo: &Path, commits: &[Commit]) -> Result<LineChanges> {
        Ok(lock(&self.line_changes)
            .get(commits)
            .cloned()
            .unwrap_or_default())
    }

    fn words_before(
        &self,
        _repo: &Path,
        commit: &Commit,
        words: &[String],
    ) -> Result<BTreeSet<String>> {
        let held = lock(&self.words_before);
        let held = held.get(commit);
        Ok(words
            .iter()
            .filter(|word| held.is_some_and(|held| held.contains(*word)))
            .cloned()
            .collect())
    }

    fn merge_base(&self, _repo: &Path, _a: &Commit, b: &Commit) -> Result<Commit> {
        Ok(lock(&self.merge_bases)
            .pop_front()
            .unwrap_or_else(|| b.clone()))
    }

    fn committed_at(&self, _repo: &Path, commit: &Commit) -> Result<Timestamp> {
        Ok(lock(&self.dates)
            .get(commit)
            .copied()
            .unwrap_or(Timestamp::EPOCH))
    }

    fn tree_id(&self, tree: &Path) -> Result<String> {
        Ok(lock(&self.tree_ids)
            .get(tree)
            .cloned()
            .unwrap_or_else(|| format!("tree of {}", tree.display())))
    }
}
