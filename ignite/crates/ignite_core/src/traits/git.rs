//! Git operations and their outcomes.

use std::collections::BTreeSet;
use std::path::Path;

use crate::ids::{Commit, Oid};
use crate::time::Timestamp;

use super::{Error, Result};

/// How a rebase ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rebase {
    /// The branch now sits on `onto`; `landed_since` commits arrived since it was last based.
    Clean {
        onto: Commit,
        head: Commit,
        landed_since: u32,
    },
    /// The rebase stopped and was aborted; these files conflicted.
    Conflict { files: Vec<String> },
}

/// How [`Git::revert`] ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RevertOutcome {
    /// One new commit on top of the tip undoes the commits; no ref was moved.
    Clean { commit: Commit },
    /// Undoing the commits on top of the tip conflicted in these files.
    Conflict { files: Vec<String> },
}

/// The lines a run of commits added and removed, as [`Git::line_changes`] reads them. Each line
/// is the text without its leading `+` or `-`; the files they belong to are not kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineChanges {
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

/// A file that a landing puts back the way it was before a recently landed commit changed it,
/// as [`Git::undone`] finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Undone {
    pub path: String,
    /// The commit whose change to the file the landing undoes.
    pub commit: Commit,
    /// That commit's subject.
    pub subject: String,
}

/// How a push ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Push {
    Pushed {
        commit: Commit,
    },
    /// The remote refused it, usually because the branch moved.
    Rejected {
        reason: String,
    },
}

pub trait Git: Send + Sync {
    /// The blob or tree ID of each path in the working tree, uncommitted edits included.
    fn object_ids(&self, tree: &Path, paths: &[String]) -> Result<Vec<(String, Oid)>>;
    /// Working-tree text for package-specific Cargo lock inputs. Without it
    /// readers conservatively hash the entire blob.
    fn worktree_file(&self, _tree: &Path, _path: &str) -> Result<Option<String>> {
        Ok(None)
    }
    /// The blob or tree ID of each path as it exists at `commit`. Missing paths are omitted.
    fn object_ids_at(
        &self,
        _tree: &Path,
        _commit: &Commit,
        _paths: &[String],
    ) -> Result<Vec<(String, Oid)>> {
        Err(git_not_supported("read object IDs at a commit"))
    }
    /// The paths that differ between two commits.
    fn changed(&self, from: &Commit, to: &Commit) -> Result<Vec<String>>;
    /// Paths among `files` whose changes between `from` and `to` touch only test-only code
    /// (such as Rust `#[cfg(test)]` items). Implementations that do not inspect file contents
    /// return an empty list.
    fn test_only_files(
        &self,
        _from: &Commit,
        _to: &Commit,
        _files: &[String],
    ) -> Result<Vec<String>> {
        Ok(Vec::new())
    }
    /// The paths a commit changed against its first parent.
    fn commit_paths(&self, _commit: &Commit) -> Result<Vec<String>> {
        Err(git_not_supported("read the paths a commit changed"))
    }
    /// The text of `path` at `commit`, or `None` when the file does not exist at that commit.
    fn read_file(&self, _commit: &Commit, _path: &str) -> Result<Option<String>> {
        Ok(None)
    }
    fn rebase_onto(&self, tree: &Path, tip: &Commit) -> Result<Rebase>;
    fn push(&self, tree: &Path, commit: &Commit, branch: &str) -> Result<Push>;
    /// The remote branch's newest commit.
    fn tip(&self, branch: &str) -> Result<Commit>;
    /// Makes `commit`'s objects present in the checkout, fetching it from the remote when it is
    /// not, so that a landing tree can be leased at it. Fakes, which never fetch, do nothing.
    fn fetch_commit(&self, _commit: &Commit) -> Result<()> {
        Ok(())
    }
    /// The remote branch's newest commit as this checkout last saw it, by a fetch or by a push
    /// from it, without asking the remote. Cheap enough to call every few seconds. Fakes, which
    /// never fetch, answer [`Git::tip`].
    fn known_tip(&self, branch: &str) -> Result<Commit> {
        self.tip(branch)
    }
    /// The commit the local ref `name` (a full name, `refs/...`) points at; `None` when there is
    /// no such ref. Cheap enough to call every second. Fakes have no refs of their own.
    fn local_ref(&self, _name: &str) -> Result<Option<Commit>> {
        Ok(None)
    }
    /// Points the local ref `name` at `commit` in the repository of `tree`, which every worktree
    /// of the repository shares.
    fn set_local_ref(&self, _tree: &Path, _name: &str, _commit: &Commit) -> Result<()> {
        Ok(())
    }
    /// Whether `ancestor` is `descendant` or one of its ancestors.
    fn is_ancestor(&self, ancestor: &Commit, descendant: &Commit) -> Result<bool>;
    /// Whether `history` holds every change under `path` that `version` holds: `version` is in
    /// its history, or reached it as other commits with the same changes, as a rebased copy of
    /// a commit does.
    fn holds_changes(&self, history: &Commit, version: &Commit, path: &str) -> Result<bool>;
    /// Pushes `commit` to the remote `branch` in place of `expected`, whether or not `commit`
    /// contains it; [`Push::Rejected`] if the branch is no longer at `expected`.
    fn replace(
        &self,
        tree: &Path,
        commit: &Commit,
        branch: &str,
        expected: &Commit,
    ) -> Result<Push>;

    /// Creates a custom remote ref if absent (`None`), or replaces exactly the observed
    /// commit. This permits divergent history when reusing a ref. Branch names are invalid.
    fn replace_observed(
        &self,
        _tree: &Path,
        _commit: &Commit,
        _name: &str,
        _expected: Option<&Commit>,
    ) -> Result<Push> {
        Err(git_not_supported("replace an observed custom ref"))
    }

    /// Advances an existing ref only from `expected` and only by fast-forward. Even a
    /// fast-forward is rejected if another writer has advanced the ref since the observation.
    fn push_expected(
        &self,
        _tree: &Path,
        _commit: &Commit,
        _branch: &str,
        _expected: &Commit,
    ) -> Result<Push> {
        Err(git_not_supported("push a fast-forward with a lease"))
    }

    /// Rebases the commits of `head` that `tip` does not hold onto `tip`, in the object
    /// database of the repository at `repo`: no working tree, index or ref changes. A commit
    /// that becomes empty is dropped. Each commit is merged with `git merge-tree --write-tree`
    /// against its own parent and written with `git commit-tree`, keeping its author, author
    /// date and message.
    fn replay(&self, repo: &Path, head: &Commit, tip: &Commit) -> Result<Rebase> {
        let _ = (repo, head, tip);
        Err(git_not_supported("replay commits"))
    }

    /// [`Git::replay`], except that a file `resolves` accepts is merged when every conflicting
    /// hunk in it only adds lines on both sides: the result keeps `tip`'s lines and then the
    /// replayed commit's. One hunk or file that does not qualify leaves the whole replay
    /// conflicting. The result may not compile, so the caller has to check it.
    fn replay_additions(
        &self,
        repo: &Path,
        head: &Commit,
        tip: &Commit,
        resolves: &dyn Fn(&str) -> bool,
    ) -> Result<Rebase> {
        let _ = resolves;
        self.replay(repo, head, tip)
    }

    /// The files whose patch differs between two versions of one change, each given as its base
    /// and its head: every file in which `after.1` differs from the change `before` merged onto
    /// `after.0`, and every file where that merge conflicts, whatever the resolution. A file the
    /// rebase merged by itself is not among them. Nothing but the object database changes.
    fn repatched(
        &self,
        repo: &Path,
        before: (&Commit, &Commit),
        after: (&Commit, &Commit),
    ) -> Result<Vec<String>> {
        let _ = (repo, before, after);
        Err(git_not_supported("compare two versions of a change"))
    }

    /// Applies only the listed commits to `tip`, in order, each against its first parent.
    /// As with [`Git::replay`], empty changes are dropped and no ref moves. There is no
    /// branch base to count from, so `landed_since` is zero.
    fn replay_selected(&self, _repo: &Path, _tip: &Commit, _commits: &[Commit]) -> Result<Rebase> {
        Err(git_not_supported("replay selected commits"))
    }

    /// Applies the net change of an exact range as one commit with one receipt.
    /// An unchanged tree returns the tip itself.
    fn replay_range(
        &self,
        _repo: &Path,
        _tip: &Commit,
        _base: &Commit,
        _commits: &[Commit],
    ) -> Result<Rebase> {
        Err(git_not_supported("replay an exact range"))
    }

    /// Writes a merge with the exact tree of the commit the caller validated and two
    /// distinct parents in the given order. The caller publishes it separately.
    fn reconcile(
        &self,
        _repo: &Path,
        _first: &Commit,
        _second: &Commit,
        _validated: &Commit,
        _message: &str,
    ) -> Result<Commit> {
        Err(git_not_supported("write a reconciliation commit"))
    }

    /// One commit on top of `tip` that undoes `commits` (oldest first), in the object database:
    /// the same three-way merge as [`Git::replay`] with the sides swapped, newest commit first.
    fn revert(
        &self,
        repo: &Path,
        tip: &Commit,
        commits: &[Commit],
        message: &str,
    ) -> Result<RevertOutcome> {
        let _ = (repo, tip, commits, message);
        Err(git_not_supported("revert commits"))
    }

    /// The lines that `commits` (oldest first, one after another on the first-parent line)
    /// added and removed together: the difference between the first commit's parent and the
    /// last commit. Binary files are left out.
    fn line_changes(&self, repo: &Path, commits: &[Commit]) -> Result<LineChanges> {
        let _ = (repo, commits);
        Err(git_not_supported("read the lines commits changed"))
    }

    /// Which of `words` occur as whole words in some text file of the first parent of
    /// `commit`.
    fn words_before(
        &self,
        repo: &Path,
        commit: &Commit,
        words: &[String],
    ) -> Result<BTreeSet<String>> {
        let _ = (repo, commit, words);
        Err(git_not_supported("search a commit's files for words"))
    }

    /// The first line of `commit`'s message.
    fn subject(&self, repo: &Path, commit: &Commit) -> Result<String> {
        let _ = (repo, commit);
        Err(git_not_supported("read a commit's subject"))
    }

    /// The newest commit that both `a` and `b` hold.
    fn merge_base(&self, repo: &Path, a: &Commit, b: &Commit) -> Result<Commit> {
        let _ = (repo, a, b);
        Err(git_not_supported("find a merge base"))
    }

    /// The stable patch IDs (`git patch-id --stable`) of the commits after `base` up to and
    /// including `head`. A rebased or cherry-picked copy of a commit has the same patch ID.
    fn patch_ids(&self, base: &Commit, head: &Commit) -> Result<BTreeSet<String>> {
        let _ = (base, head);
        Err(git_not_supported("compute patch IDs"))
    }

    /// Whether `head` holds the change that the tip round's `revert` undid, so that a landing
    /// from `base` to `head` applied a reverted ticket's work again. `landed` names the ticket's
    /// reverted commits when `revert` undid a range of landings, and is empty when `revert`
    /// undid only this ticket's. See `ignite_git::restored`.
    fn restores(
        &self,
        base: &Commit,
        head: &Commit,
        revert: &Commit,
        landed: &[Commit],
    ) -> Result<bool> {
        let _ = (base, head, revert, landed);
        Err(git_not_supported(
            "tell whether a reverted change was restored",
        ))
    }

    /// The files the landing from `base` to `head` puts back the way they were before a recent
    /// commit changed them, without naming that commit. See `ignite_git::stale`.
    fn undone(&self, base: &Commit, head: &Commit) -> Result<Vec<Undone>> {
        let _ = (base, head);
        Err(git_not_supported(
            "tell which recent commits a landing undoes",
        ))
    }

    /// When `commit` was committed (its committer date).
    fn committed_at(&self, repo: &Path, commit: &Commit) -> Result<Timestamp> {
        let _ = (repo, commit);
        Err(git_not_supported("read a commit's date"))
    }

    /// The tree ID a commit of every file on disk in `tree` would have, uncommitted and
    /// untracked files included, without writing a commit or changing the index.
    fn tree_id(&self, tree: &Path) -> Result<String> {
        let _ = tree;
        Err(git_not_supported("compute a tree ID"))
    }
}

/// The error of a [`Git`] method that an implementation does not provide yet.
fn git_not_supported(what: &str) -> Error {
    Error::Invalid(format!("this git client cannot {what} yet"))
}
