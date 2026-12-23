//! How many files matching some pathspecs a commit holds, and how each commit before it changed
//! that number, which together give the number at any earlier moment.

use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};

use crate::cmd;

/// The change one commit made to the number of matching files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    /// The commit's committer date, which a rebase before landing renews.
    pub at: Timestamp,
    /// Files added minus files deleted. A file moved from one matching path to another counts
    /// as neither.
    pub net: i64,
}

/// How many files of `commit` match `pathspecs`.
pub fn at(repo: &Path, commit: &Commit, pathspecs: &[String]) -> Result<usize> {
    // `git ls-tree` takes no glob pathspecs, so this lists the difference from the empty tree.
    let empty = cmd::run(repo, ["hash-object", "-t", "tree", "--stdin"])?;
    let mut args = vec!["diff", "--name-only", "--no-renames", "-z"];
    args.extend([empty.trim(), commit.as_str(), "--"]);
    args.extend(pathspecs.iter().map(String::as_str));
    let names = cmd::run(repo, args)?;
    Ok(names.split('\0').filter(|name| !name.is_empty()).count())
}

/// Whether any file matching `pathspecs` differs between two commits.
pub fn differ(repo: &Path, old: &Commit, new: &Commit, pathspecs: &[String]) -> Result<bool> {
    let mut args = vec!["diff", "--name-only", old.as_str(), new.as_str(), "--"];
    args.extend(pathspecs.iter().map(String::as_str));
    Ok(!cmd::run(repo, args)?.is_empty())
}

/// Every change to the number of files matching `pathspecs` that `tip`'s first-parent history
/// made after `since`, newest first. A merge counts as the change it made to its first parent.
pub fn changes(
    repo: &Path,
    tip: &Commit,
    since: Timestamp,
    pathspecs: &[String],
) -> Result<Vec<Change>> {
    let since = format!("--since={since}");
    let mut args = vec!["log", "--first-parent", "-m", "--no-renames"];
    args.extend(["--diff-filter=AD", "--name-status", "--format=@%ct"]);
    args.extend([since.as_str(), tip.as_str(), "--"]);
    args.extend(pathspecs.iter().map(String::as_str));
    let mut found: Vec<Change> = Vec::new();
    for line in cmd::run(repo, args)?.lines() {
        if let Some(seconds) = line.strip_prefix('@') {
            let seconds: u32 = seconds
                .parse()
                .map_err(|_| Error::Invalid(format!("git gave the commit time {seconds:?}")))?;
            found.push(Change {
                at: Timestamp::EPOCH.plus_seconds(f64::from(seconds)),
                net: 0,
            });
        } else if let Some(change) = found.last_mut() {
            match line.as_bytes().first() {
                Some(b'A') => change.net += 1,
                Some(b'D') => change.net -= 1,
                _ => {}
            }
        }
    }
    found.retain(|change| change.net != 0);
    Ok(found)
}
