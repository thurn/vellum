//! Saving a tree's work before it is reset: whatever is not committed becomes one commit on top
//! of the tree's `HEAD`, and that commit is pushed to a branch of its own on the remote.
//!
//! The commit is made through a temporary index with `git commit-tree`, so the tree's branch,
//! index and files are never touched. A failed push therefore leaves the tree exactly as it was.
//! A tree in the middle of a rebase is saved as it is: its `HEAD` is the rebase's progress, and
//! files with conflicts are saved with their conflict markers.

use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::refname;
use ignite_core::traits::{Error, Push, Result};

use crate::{cmd, push};

/// What [`save`] pushed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    /// The commit now at the remote branch.
    pub commit: Commit,
    pub branch: String,
    /// The paths that were not committed and went into the commit made at save, as
    /// `git status` names them. Empty when everything was committed and `commit` is `HEAD`.
    pub uncommitted: Vec<String>,
}

/// Saves the tree's work to `branch` on `remote`, replacing whatever that branch held. `branch`
/// is a branch name or a full ref name ([`refname`]).
///
/// When the tree holds edits that are not committed, they become one commit with `message` on
/// top of `HEAD`. The push is forced: the branch belongs to one ticket, and a rebase in an
/// earlier session may have rewritten it. A push the remote refuses is [`Error::Conflict`]; a
/// remote that cannot be reached is [`Error::Unreachable`].
pub fn save(tree: &Path, remote: &str, branch: &str, message: &str) -> Result<Saved> {
    force(tree, remote, snapshot(tree, branch, message)?)
}

/// Saves the local branch `local`, which need not be checked out, to `branch` on `remote` as
/// [`save`] does, for a tree that holds two tickets' work on two branches. `None` when the tree
/// has no such branch.
pub fn save_branch(tree: &Path, remote: &str, local: &str, branch: &str) -> Result<Option<Saved>> {
    let name = format!("refs/heads/{local}^{{commit}}");
    let Ok(at) = cmd::run(tree, ["rev-parse", "--verify", "--quiet", &name]) else {
        return Ok(None);
    };
    let commit = Commit::new(at.trim()).map_err(|e| Error::Invalid(e.to_string()))?;
    let saved = Saved {
        commit,
        branch: branch.to_owned(),
        uncommitted: Vec::new(),
    };
    force(tree, remote, saved).map(Some)
}

fn force(tree: &Path, remote: &str, saved: Saved) -> Result<Saved> {
    let branch = saved.branch.as_str();
    let commit = &saved.commit;
    let target = refname::remote_ref(branch);
    let refspec = format!("+{commit}:{target}");
    let mut push = cmd::git(tree, ["push", "--porcelain", remote, &refspec]);
    let out = cmd::output(&mut push)?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().find(|line| {
        line.split('\t')
            .nth(1)
            .and_then(|refs| refs.split_once(':'))
            .is_some_and(|(_, to)| to == target)
    });
    match line {
        Some(line) if line.starts_with('!') => Err(Error::Conflict(format!(
            "the remote refused {branch}: {}",
            line.split('\t').nth(2).unwrap_or(line)
        ))),
        Some(_) if out.status.success() => Ok(saved),
        _ => Err(Error::Unreachable(cmd::failure(&push, &out))),
    }
}

/// Saves the tree's work as [`save`] does, but into the git bundle `file` instead of pushing
/// it, for a worker that may push no ref but a branch. The bundle's one head is a temporary
/// local ref named `branch` under `refs/ignite-bundle/`, deleted again before this returns, and
/// it leaves out every commit `base` (such as `origin/staging`) already has. Returns what was
/// saved with how many commits the bundle holds, or `None` when the tree holds no commit that
/// `base` lacks, so there is nothing to save.
pub fn bundle(
    tree: &Path,
    branch: &str,
    message: &str,
    base: &str,
    file: &Path,
) -> Result<Option<(Saved, u32)>> {
    write_bundle(tree, snapshot(tree, branch, message)?, base, file)
}

/// Bundles the exact commit the caller inspected, returning the number of commits
/// that `base` lacks. A count of zero means no bundle was written.
pub fn bundle_count(
    tree: &Path,
    commit: &Commit,
    branch: &str,
    base: &str,
    file: &Path,
) -> Result<u32> {
    let saved = Saved {
        commit: commit.clone(),
        branch: branch.to_owned(),
        uncommitted: Vec::new(),
    };
    Ok(write_bundle(tree, saved, base, file)?.map_or(0, |(_, count)| count))
}

/// Writes `commit` of the repository at `tree` into the git bundle `file` as [`bundle`] does, for
/// a commit that no branch or `HEAD` names. Returns `false` when `base` already has it.
pub fn bundle_commit(
    tree: &Path,
    commit: &Commit,
    branch: &str,
    base: &str,
    file: &Path,
) -> Result<bool> {
    Ok(bundle_count(tree, commit, branch, base, file)? > 0)
}

/// Writes `saved.commit`, less every commit `base` has, into the bundle `file` (see [`bundle`]).
fn write_bundle(
    tree: &Path,
    saved: Saved,
    base: &str,
    file: &Path,
) -> Result<Option<(Saved, u32)>> {
    let branch = &saved.branch;
    let range = format!("{base}..{}", saved.commit);
    let count: u32 = cmd::run(tree, ["rev-list", "--count", &range])?
        .trim()
        .parse()
        .unwrap_or(0);
    if count == 0 {
        return Ok(None);
    }
    let named = format!("refs/ignite-bundle/{}", branch.trim_start_matches("refs/"));
    cmd::run(tree, ["update-ref", &named, saved.commit.as_str()])?;
    let mut create = cmd::git(tree, ["bundle", "create", "--quiet"]);
    create.arg(file).arg(&named).arg(format!("^{base}"));
    let created = cmd::checked(&mut create);
    let _ = cmd::run(tree, ["update-ref", "-d", &named]);
    created?;
    Ok(Some((saved, count)))
}

/// Saves against the remote ref the caller observed. With no observed ref, the push can
/// only create it. The caller rechecks the claim after the snapshot and before the push.
pub fn save_if(
    tree: &Path,
    remote: &str,
    branch: &str,
    message: &str,
    expected: Option<&Commit>,
    ready: &dyn Fn() -> Result<bool>,
) -> Result<Option<Saved>> {
    let saved = snapshot(tree, branch, message)?;
    if !ready()? {
        return Ok(None);
    }
    match push::replace_observed(tree, remote, &saved.commit, branch, expected)? {
        Push::Pushed { .. } => Ok(Some(saved)),
        Push::Rejected { reason } => Err(Error::Conflict(format!(
            "the saved branch {branch} changed during recovery: {reason}"
        ))),
    }
}

fn snapshot(tree: &Path, branch: &str, message: &str) -> Result<Saved> {
    let head = head(tree)?;
    let uncommitted = uncommitted(tree)?;
    let commit = if uncommitted.is_empty() {
        head
    } else {
        commit_working_tree(tree, &head, message)?
    };
    Ok(Saved {
        commit,
        branch: branch.to_owned(),
        uncommitted,
    })
}

/// The commit at the tree's `HEAD`.
fn head(tree: &Path) -> Result<Commit> {
    cmd::commit(&cmd::run(tree, ["rev-parse", "--verify", "HEAD^{commit}"])?)
}

/// The paths `git status` lists, untracked files included and ignored ones left out.
pub fn uncommitted(tree: &Path) -> Result<Vec<String>> {
    // `--no-optional-locks` stops status from refreshing and rewriting the real index.
    let status = cmd::run(
        tree,
        [
            "--no-optional-locks",
            "status",
            "--porcelain",
            "-z",
            "--no-renames",
            "--untracked-files=all",
        ],
    )?;
    Ok(status
        .split('\0')
        .filter(|entry| entry.len() > 3)
        .map(|entry| entry[3..].to_owned())
        .collect())
}

/// Commits every file of the working tree on top of `head` without moving any ref.
fn commit_working_tree(tree: &Path, head: &Commit, message: &str) -> Result<Commit> {
    // Staging all files also settles each conflict with the file as it stands.
    let root = crate::treehash::write_tree(tree, &["."])?;
    cmd::commit(&cmd::run(
        tree,
        [
            "commit-tree",
            root.as_str(),
            "-p",
            head.as_str(),
            "-m",
            message,
        ],
    )?)
}
