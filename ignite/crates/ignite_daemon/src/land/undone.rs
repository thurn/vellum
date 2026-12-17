//! Refuses a landing that puts files back the way they were before recently landed commits
//! without naming those commits (see `ignite_git::stale`).

use std::collections::BTreeMap;

use ignite_core::ids::Commit;
use ignite_core::protocol::client::Exit;
use ignite_core::traits::Undone;

use super::{Stop, line, stop};
use crate::server::Context;

/// A single file put back is common and harmless (a pin or a list set back by a later change),
/// so the landing asks only from two files on.
const MIN_FILES: usize = 2;

/// `Err` when the landing from `onto` to `head` puts back [`MIN_FILES`] or more files without
/// naming the commits it undoes. A failure to tell is printed and lets the landing go on.
pub(super) fn refuse(ctx: &Context, onto: &Commit, head: &Commit) -> Result<(), Stop> {
    let undone = match ctx.git.undone(onto, head) {
        Ok(undone) => undone,
        Err(error) => {
            eprintln!("ignite: could not tell which recent commits this landing undoes: {error}");
            return Ok(());
        }
    };
    if undone.len() < MIN_FILES {
        return Ok(());
    }
    Err(stop(Exit::Conflict, &lines(onto, &undone)))
}

fn lines(onto: &Commit, undone: &[Undone]) -> Vec<(String, String)> {
    let mut by_commit: BTreeMap<&Commit, (&str, Vec<&str>)> = BTreeMap::new();
    for one in undone {
        by_commit
            .entry(&one.commit)
            .or_insert((one.subject.as_str(), Vec::new()))
            .1
            .push(one.path.as_str());
    }
    let mut out = vec![line(
        "refused",
        format!(
            "this landing puts {} files back the way they were before {} recently landed \
             commits, and its messages do not name them",
            undone.len(),
            by_commit.len()
        ),
    )];
    for (commit, (subject, paths)) in &by_commit {
        out.push(line(
            "undoes",
            format!("{} {subject}: {}", short(commit), paths.join(", ")),
        ));
    }
    let files: Vec<&str> = undone.iter().map(|one| one.path.as_str()).collect();
    out.push(line(
        "next",
        format!(
            "if you did not mean to change these files, your working files were older than \
             your branch when you committed: run `git checkout {} -- {}` to take the tip's \
             version, amend the commit and land again. If you meant to undo those commits, \
             add an `Undoes: <commit>` line for each to the commit message and land again.",
            short(onto),
            files.join(" ")
        ),
    ));
    out
}

fn short(commit: &Commit) -> &str {
    commit.as_str().get(..10).unwrap_or(commit.as_str())
}

#[cfg(test)]
#[path = "undone_tests.rs"]
mod tests;
