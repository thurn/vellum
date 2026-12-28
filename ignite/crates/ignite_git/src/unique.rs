//! What a tree's commits would still add to the integration branch, compared by content.
//!
//! A commit can be missing from the integration branch by ID while all of its work is there, as
//! when a tree restored from a saved branch holds commits that reached the branch rebased or
//! combined with a repair. Merging them into the branch's tip then changes no file.

use std::collections::BTreeSet;
use std::path::Path;

use ignite_core::ids::Commit;
use ignite_core::traits::{Error, Result};

use crate::{cmd, objects};

/// The paths where `HEAD` and the ticket branch are not already part of the tip.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unique {
    /// Files that merging would change.
    pub changed: BTreeSet<String>,
    /// Files that conflict, so that nothing shows their work is on the tip.
    pub conflicts: BTreeSet<String>,
}

impl Unique {
    /// Whether merging would change nothing, so the tip holds all the work.
    #[must_use]
    pub fn is_none(&self) -> bool {
        self.changed.is_empty() && self.conflicts.is_empty()
    }
}

/// Merges `HEAD` and `branch` of `tree` each into `tip` in the object database, leaving the
/// tree's files, index and refs alone. The configured merge drivers are replaced by one that
/// always conflicts, since a driver may resolve a file by dropping one side's lines.
pub fn unique_work(tree: &Path, branch: &str, tip: &Commit) -> Result<Unique> {
    objects::require_merge_tree(tree)?;
    let wanted = objects::tree_of(tree, tip)?;
    let drivers = disabled_drivers(tree)?;
    let mut unique = Unique::default();
    for name in ["HEAD".to_owned(), format!("refs/heads/{branch}")] {
        let spec = format!("{name}^{{commit}}");
        let head = cmd::commit(cmd::run(tree, ["rev-parse", "--verify", &spec])?.trim())?;
        let mut args = drivers.clone();
        args.extend(
            [
                "merge-tree",
                "--write-tree",
                "--name-only",
                "--no-messages",
                "-z",
                tip.as_str(),
                head.as_str(),
            ]
            .map(str::to_owned),
        );
        let mut command = cmd::git(tree, &args);
        let out = cmd::output(&mut command)?;
        let text = String::from_utf8_lossy(&out.stdout);
        let mut fields = text.split('\0').filter(|field| !field.is_empty());
        let merged = fields.next().map(str::trim);
        match (out.status.code(), merged) {
            (Some(0), Some(merged)) if merged == wanted => {}
            (Some(0), Some(merged)) => {
                let diff = ["diff", "--name-only", "--no-renames", "-z", &wanted, merged];
                let paths = cmd::run(tree, diff)?;
                let paths = paths.split('\0').filter(|path| !path.is_empty());
                unique.changed.extend(paths.map(str::to_owned));
            }
            (Some(1), Some(_)) => unique.conflicts.extend(fields.map(str::to_owned)),
            _ => return Err(Error::Io(cmd::failure(&command, &out))),
        }
    }
    Ok(unique)
}

/// `-c` arguments that make every configured merge driver fail.
fn disabled_drivers(tree: &Path) -> Result<Vec<String>> {
    let pattern = r"^merge\..*\.driver$";
    let mut command = cmd::git(tree, ["config", "--name-only", "--get-regexp", pattern]);
    let out = cmd::output(&mut command)?;
    // Status 1 means that no key matches.
    if !matches!(out.status.code(), Some(0 | 1)) {
        return Err(Error::Io(cmd::failure(&command, &out)));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .flat_map(|key| ["-c".to_owned(), format!("{key}=false")])
        .collect())
}
