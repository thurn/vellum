//! Rebasing and reverting commits in git's object database.
//!
//! [`crate::rebase::onto`] runs `git rebase` in the ticket tree, which rewrites the tree's files,
//! so the build that `ignite check` made there no longer matches and the landing compiles
//! everything that landed since the ticket started: on 2026-11-19 that was about 25 CPU-minutes
//! per landing on one machine. A landing that already has a passing gate for its files needs
//! only the rebased commit, so [`replay`] makes it with [`crate::objects`] and leaves every
//! working tree, index and ref as it was. [`revert`] does the same for the commit that undoes a
//! landing which broke the build.

use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::traits::{Error, Rebase, Result, RevertOutcome};

use crate::committed::{IGNITE_EMAIL, IGNITE_NAME};
use crate::objects::{self, Merged};
use crate::{additions, cmd, refs};

/// Rebases the commits of `head` that `tip` does not hold onto `tip`, keeping each commit's
/// author, author date and message, and dropping a commit whose change `tip` already has.
///
/// Like `git rebase`, merge commits are left out and the commits of the branches they merged
/// are replayed one by one. The committer is whoever git's configuration names, as for
/// `git rebase`.
pub fn replay(repo: &Path, head: &Commit, tip: &Commit) -> Result<Rebase> {
    replay_additions(repo, head, tip, &|_| false)
}

/// [`replay`], resolving the conflicts that [`ignite_core::traits::Git::replay_additions`]
/// allows in the files `resolves` accepts.
pub fn replay_additions(
    repo: &Path,
    head: &Commit,
    tip: &Commit,
    resolves: &dyn Fn(&str) -> bool,
) -> Result<Rebase> {
    objects::require_merge_tree(repo)?;
    let base = objects::merge_base(repo, head, tip)?;
    let landed_since = count(repo, &base, tip)?;
    let range = format!("{tip}..{head}");
    let commits = cmd::run(
        repo,
        [
            "rev-list",
            "--reverse",
            "--topo-order",
            "--no-merges",
            &range,
        ],
    )?;

    apply(
        repo,
        tip,
        commits.lines().map(cmd::commit),
        landed_since,
        None,
        resolves,
    )
}

/// The files whose patch differs between two versions of one change (see
/// [`ignite_core::traits::Git::repatched`]).
pub fn repatched(
    repo: &Path,
    before: (&Commit, &Commit),
    after: (&Commit, &Commit),
) -> Result<Vec<String>> {
    objects::require_merge_tree(repo)?;
    let (merged, conflicts) = objects::merge_all(repo, before.0, after.0, before.1)?;
    let resolved = objects::tree_of(repo, after.1)?;
    let differing = cmd::run(
        repo,
        [
            "diff-tree",
            "-r",
            "-z",
            "--no-renames",
            "--name-only",
            &merged,
            &resolved,
        ],
    )?;
    let mut files = conflicts.unwrap_or_default();
    files.extend(
        differing
            .split('\0')
            .filter(|path| !path.is_empty())
            .map(str::to_owned),
    );
    files.sort();
    files.dedup();
    Ok(files)
}

/// Replays only the specified patches, in caller order. No other ancestor is included.
pub fn replay_selected(repo: &Path, tip: &Commit, commits: &[Commit]) -> Result<Rebase> {
    objects::require_merge_tree(repo)?;
    apply(
        repo,
        tip,
        commits.iter().cloned().map(Ok),
        0,
        None,
        &|_| false,
    )
}

/// A repair may edit a line twice. Replaying its intermediate versions
/// separately could conflict even when staging already has the final edit.
/// Use the recorded base even when the branches share more recent history.
pub fn replay_range(
    repo: &Path,
    tip: &Commit,
    base: &Commit,
    commits: &[Commit],
) -> Result<Rebase> {
    objects::require_merge_tree(repo)?;
    let end = commits
        .last()
        .ok_or_else(|| Error::Invalid("empty repair range".into()))?;
    if !refs::is_ancestor(repo, base, end)? || refs::commits_between(repo, base, end)? != commits {
        return Err(Error::Invalid(
            "the repair range differs from the recorded commits".into(),
        ));
    }
    apply(
        repo,
        tip,
        std::iter::once(Ok(end.clone())),
        0,
        Some(base),
        &|_| false,
    )
}

fn apply(
    repo: &Path,
    tip: &Commit,
    commits: impl Iterator<Item = Result<Commit>>,
    landed_since: u32,
    base: Option<&Commit>,
    resolves: &dyn Fn(&str) -> bool,
) -> Result<Rebase> {
    let mut parent = tip.clone();
    let mut parent_tree = objects::tree_of(repo, tip)?;
    for commit in commits {
        let commit = commit?;
        let original_parent = match base {
            Some(base) => base.clone(),
            None => objects::parent_of(repo, &commit)?,
        };
        let tree = match additions::merge(repo, &original_parent, &parent, &commit, resolves)? {
            Merged::Clean(tree) => tree,
            Merged::Conflict(files) => return Ok(Rebase::Conflict { files }),
        };
        if tree == parent_tree {
            continue;
        }
        let info = objects::info(repo, &commit)?;
        parent = objects::commit_tree(
            repo,
            &tree,
            &[&parent],
            &info.message,
            &[
                ("GIT_AUTHOR_NAME", info.author_name.as_str()),
                ("GIT_AUTHOR_EMAIL", info.author_email.as_str()),
                ("GIT_AUTHOR_DATE", info.author_date.as_str()),
            ],
        )?;
        parent_tree = tree;
    }
    Ok(Rebase::Clean {
        onto: tip.clone(),
        head: parent,
        landed_since,
    })
}

/// One commit whose parent is `tip` and which undoes `commits` (oldest first), written by
/// Ignite's identity with `message`.
///
/// Each commit C, newest first, is undone by merging C's parent into the result so far with C
/// as the base. A later commit on `tip` that changed the same lines makes that merge conflict,
/// and the conflicting files are returned.
pub fn revert(
    repo: &Path,
    tip: &Commit,
    commits: &[Commit],
    message: &str,
) -> Result<RevertOutcome> {
    objects::require_merge_tree(repo)?;
    // `merge-tree` merges commits, so each step but the last is kept as a commit no ref holds.
    let mut current = tip.clone();
    let mut tree = objects::tree_of(repo, tip)?;
    for commit in commits.iter().rev() {
        let parent = objects::parent_of(repo, commit)?;
        tree = match objects::merge(repo, commit, &current, &parent)? {
            Merged::Clean(tree) => tree,
            Merged::Conflict(files) => return Ok(RevertOutcome::Conflict { files }),
        };
        current = objects::commit_tree(repo, &tree, &[&current], "ignite: revert step", IDENTITY)?;
    }
    let commit = authored_commit(repo, &tree, &[tip], message)?;
    Ok(RevertOutcome::Clean { commit })
}

/// Records the caller's validated result as a merge. Merging the parents again could
/// restore a change that the caller deliberately left out.
pub fn reconcile(
    repo: &Path,
    first: &Commit,
    second: &Commit,
    validated: &Commit,
    message: &str,
) -> Result<Commit> {
    // Git silently drops duplicate parents, including different abbreviations of one ID.
    let first = refs::local_commit(repo, first.as_str())?;
    let second = refs::local_commit(repo, second.as_str())?;
    if first == second {
        return Err(Error::Invalid(
            "reconciliation needs distinct parents".into(),
        ));
    }
    let tree = objects::tree_of(repo, validated)?;
    authored_commit(repo, &tree, &[&first, &second], message)
}

const IDENTITY: &[(&str, &str)] = &[
    ("GIT_AUTHOR_NAME", IGNITE_NAME),
    ("GIT_AUTHOR_EMAIL", IGNITE_EMAIL),
    ("GIT_COMMITTER_NAME", IGNITE_NAME),
    ("GIT_COMMITTER_EMAIL", IGNITE_EMAIL),
];

fn authored_commit(repo: &Path, tree: &str, parents: &[&Commit], message: &str) -> Result<Commit> {
    let mut message = message.to_owned();
    if !message.ends_with('\n') {
        message.push('\n');
    }
    objects::commit_tree(repo, tree, parents, &message, IDENTITY)
}

/// How many commits `to` holds that `from` does not.
fn count(repo: &Path, from: &Commit, to: &Commit) -> Result<u32> {
    cmd::run(repo, ["rev-list", "--count", &format!("{from}..{to}")])?
        .trim()
        .parse::<u32>()
        .map_err(|error| Error::Io(format!("git rev-list --count: {error}")))
}
