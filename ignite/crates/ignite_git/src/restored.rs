//! Whether a landing brings back a change that a tip round reverted.
//!
//! A tip round that reverts a landing reopens its ticket, and the next landing of that ticket
//! has to apply the reverted work again together with its fix. A landing that pushes only the
//! fix leaves the work reverted while the ticket closes as done, which is how a whole feature
//! once disappeared from the integration branch with its ticket marked landed.
//!
//! [`first_missing`] answers a stricter question for a change that a release train excluded: whether
//! a branch still holds every one of a list of commits, judged by its files alone.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};

use ignite_core::ids::Commit;
use ignite_core::traits::{Error, Result};

use crate::cmd;

/// Whether `head` holds the change that `revert` undid. `landed` names the reverted commits
/// (oldest first) when the revert undid a range of landings and only these are this ticket's;
/// when it is empty, the change is the inverse of `revert` itself. `head` holds it when:
///
/// - a commit after `base` up to `head` is a revert of `revert` (its message says "This
///   reverts commit <revert>", as `git revert` writes it), or every one of `landed` was
///   cherry-picked with `-x` ("cherry picked from commit <commit>");
/// - the change is empty;
/// - or the change applies in reverse to `head`'s tree, so every line it added is there and
///   every line it removed is gone.
pub fn restores(
    repo: &Path,
    base: &Commit,
    head: &Commit,
    revert: &Commit,
    landed: &[Commit],
) -> Result<bool> {
    let range = format!("{base}..{head}");
    let messages = cmd::run(repo, ["log", "--format=%B", &range])?;
    if marks(&messages, "This reverts commit ", revert)
        || (!landed.is_empty()
            && landed
                .iter()
                .all(|commit| marks(&messages, "cherry picked from commit ", commit)))
    {
        return Ok(true);
    }
    let (from, to) = match (landed.first(), landed.last()) {
        (Some(first), Some(last)) => (format!("{first}^"), last.to_string()),
        _ => (revert.to_string(), format!("{revert}^")),
    };
    let diff = cmd::run(repo, ["diff", "--binary", &from, &to])?;
    if diff.trim().is_empty() {
        return Ok(true);
    }
    applies_in_reverse(repo, head, &diff)
}

/// Whether `text` holds `prefix` followed by an ID naming `commit`: the same commit, written
/// in full or abbreviated to at least seven characters on either side.
fn marks(text: &str, prefix: &str, commit: &Commit) -> bool {
    let wanted = commit.as_str();
    text.match_indices(prefix).any(|(at, _)| {
        let named: String = text[at + prefix.len()..]
            .chars()
            .take_while(char::is_ascii_hexdigit)
            .collect();
        named.len() >= 7 && (named.starts_with(wanted) || wanted.starts_with(named.as_str()))
    })
}

/// Whether `diff` applies in reverse to `head`'s tree, checked in a temporary index beside the
/// repository's own, so that no working tree, index or ref changes.
fn applies_in_reverse(repo: &Path, head: &Commit, diff: &str) -> Result<bool> {
    ScratchIndex::of(repo, head)?.undo(repo, diff)
}

/// The first of `commits` (oldest first) whose change `head`'s tree no longer holds, or `None`
/// when it holds them all. The commits are undone in a temporary index from the newest to the
/// oldest, so a later commit of the list may change the same lines as an earlier one. A change
/// that a commit outside the list has since rewritten counts as missing, because nothing here can
/// tell a rewrite from a loss. Commit messages are not read: a revert of a revert may itself have
/// been reverted.
pub fn first_missing(repo: &Path, head: &Commit, commits: &[Commit]) -> Result<Option<Commit>> {
    let index = ScratchIndex::of(repo, head)?;
    for commit in commits.iter().rev() {
        let (parent, own) = (format!("{commit}^"), commit.to_string());
        let diff = cmd::run(repo, ["diff", "--binary", "--no-renames", &parent, &own])?;
        if !diff.trim().is_empty() && !index.undo(repo, &diff)? {
            return Ok(Some(commit.clone()));
        }
    }
    Ok(None)
}

/// A temporary index file, deleted when dropped.
struct ScratchIndex(PathBuf);

impl ScratchIndex {
    /// An index that holds `head`'s tree.
    fn of(repo: &Path, head: &Commit) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let real = cmd::run(
            repo,
            ["rev-parse", "--path-format=absolute", "--git-path", "index"],
        )?;
        let index = Self(PathBuf::from(format!(
            "{}.ignite-restored-{}-{}",
            real.trim(),
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        let mut fill = cmd::git(repo, ["read-tree", head.as_str()]);
        fill.env("GIT_INDEX_FILE", &index.0);
        cmd::checked(&mut fill)?;
        Ok(index)
    }

    /// Applies `diff` in reverse, and says whether it applied. The index is unchanged when it
    /// did not.
    fn undo(&self, repo: &Path, diff: &str) -> Result<bool> {
        let mut apply = cmd::git(repo, ["apply", "--cached", "-R", "-"]);
        apply
            .env("GIT_INDEX_FILE", &self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = apply
            .spawn()
            .map_err(|error| Error::Io(format!("cannot run git: {error}")))?;
        if let Some(mut stdin) = child.stdin.take() {
            // A patch git refuses part way through closes the pipe; the exit status says so.
            let _ = stdin.write_all(diff.as_bytes());
        }
        let status = child
            .wait()
            .map_err(|error| Error::Io(format!("cannot run git: {error}")))?;
        Ok(status.success())
    }
}

impl Drop for ScratchIndex {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[cfg(test)]
#[path = "restored_tests.rs"]
mod tests;
