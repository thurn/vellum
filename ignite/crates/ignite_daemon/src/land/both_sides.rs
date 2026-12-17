//! Which checks of a build family a replay runs again (`[land] recheck_builds`).
//!
//! Let G be the commit the gate passed on (the change on its gated base), T the tip the change
//! is replayed onto and R the replayed commit. R differs from G only in the paths the commits
//! landed since the gated base edit, and from T only in the paths the change edits. So a check
//! none of whose inputs at R the landed commits touch has G's result, which passed, and one none
//! of whose inputs the change touches has T's result, which the tip's own gate or tip
//! verification judged. Only a check both sides touch can fail at R alone, so only those run
//! again.
//!
//! The replay used to run every check of each family. From 2026-12-14 4:00 PM to 2026-12-17
//! 2:00 AM Pacific that cost about 42 core-hours a week on the fleet, most of it building and
//! linting packages that only one side touched.
//!
//! A path one side deletes is not among any input at R, though a check may have read it at G or
//! T. It counts as touching every check that reads anything in the nearest directory above it
//! that R still holds: the directory where the deleted file sat beside the files that used it.

use std::collections::HashSet;

use ignite_core::ids::CheckName;

use crate::checks::run_reads::RunReads;
use crate::checks::{Keyed, OpenTree, Prepared};
use crate::server::Context;

/// The paths each side of a replay edits, by verdict: the change's own on the replayed commit,
/// and those the commits landed since its gated base edit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sides {
    pub change: Vec<String>,
    pub landed: Vec<String>,
}

impl Sides {
    /// The sides measured against a replayed tree whose tracked files are `tracked`.
    pub fn at<'a>(&self, tracked: impl IntoIterator<Item = &'a str>) -> Touching {
        let tracked: HashSet<&str> = tracked.into_iter().collect();
        let deletes = |paths: &[String]| paths.iter().any(|p| !tracked.contains(p.as_str()));
        // The directories that hold a tracked file, which only a deletion needs.
        let dirs: HashSet<&str> = if deletes(&self.change) || deletes(&self.landed) {
            tracked.iter().flat_map(|path| above(path)).collect()
        } else {
            HashSet::new()
        };
        Touching {
            change: Side::new(&self.change, &tracked, &dirs),
            landed: Side::new(&self.landed, &tracked, &dirs),
        }
    }

    /// Keeps, of the checks in `prepared` of the `whole` families that `named` does not name,
    /// only those whose inputs in `tree` both sides touch. A check manifest counts as an input
    /// of every check, since it holds the check's command.
    pub(crate) fn narrow(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        prepared: &mut [Prepared],
        named: &[CheckName],
        whole: &[&str],
    ) {
        let touching = self.at(tree.tracked.iter().map(String::as_str));
        let manifests = ctx.config.repository.checks.to_string_lossy();
        let manifests = manifests.replace('\\', "/");
        for listed in prepared {
            listed.keyed.retain(|keyed| {
                let check = &keyed.listed.check;
                named.contains(check)
                    || !whole.contains(&check.family())
                    || touching.both(keyed_inputs(keyed).chain([manifests.as_str()]))
            });
        }
    }
}

/// The paths `keyed`'s result key hashes, with the files its kept read list adds. A check whose
/// run-time reads are unknown reads the root, so every path touches it.
fn keyed_inputs(keyed: &Keyed) -> impl Iterator<Item = &str> + Clone {
    let reads: &[String] = match &keyed.reads {
        RunReads::Known { added, .. } => added,
        _ => &[],
    };
    let unknown = matches!(keyed.reads, RunReads::Unknown { .. });
    keyed
        .inputs
        .iter()
        .map(|(path, _)| path.as_str())
        .chain(reads.iter().map(String::as_str))
        .chain(unknown.then_some(""))
}

/// [`Sides`] indexed for testing a check's inputs.
pub struct Touching {
    change: Side,
    landed: Side,
}

impl Touching {
    /// Whether both sides touch a check whose inputs at the replayed commit are `inputs`: the
    /// files and directories its result key hashes.
    pub fn both<'a>(&self, inputs: impl Iterator<Item = &'a str> + Clone) -> bool {
        self.change.touches(inputs.clone()) && self.landed.touches(inputs)
    }
}

struct Side {
    /// Each path the side edits, with every directory above it ("" for the root): an input that
    /// is one of these is that file, or a directory holding it.
    reach: HashSet<String>,
    /// For each path the side deletes, the nearest directory above it that still holds a
    /// tracked file ("" for the root).
    near: HashSet<String>,
}

impl Side {
    fn new(paths: &[String], tracked: &HashSet<&str>, dirs: &HashSet<&str>) -> Self {
        let mut reach = HashSet::new();
        let mut near = HashSet::new();
        for path in paths {
            reach.insert(path.clone());
            reach.extend(above(path).map(str::to_owned));
            if !tracked.contains(path.as_str()) {
                let dir = above(path).find(|dir| dirs.contains(dir)).unwrap_or("");
                near.insert(dir.to_owned());
            }
        }
        Self { reach, near }
    }

    fn touches<'a>(&self, mut inputs: impl Iterator<Item = &'a str>) -> bool {
        inputs.any(|input| {
            let input = input.trim_end_matches('/');
            self.reach.contains(input)
                || (!self.near.is_empty()
                    && (self.near.contains(input) || above(input).any(|d| self.near.contains(d))))
        })
    }
}

/// The directories above `path`, nearest first, ending with "" for the root.
fn above(path: &str) -> impl Iterator<Item = &str> {
    let mut rest = Some(path);
    std::iter::from_fn(move || {
        let current = rest?;
        let dir = current.rfind('/').map_or("", |at| &current[..at]);
        rest = (!dir.is_empty()).then_some(dir);
        Some(dir)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sides(change: &[&str], landed: &[&str]) -> Sides {
        let owned = |paths: &[&str]| paths.iter().map(|p| (*p).to_owned()).collect();
        Sides {
            change: owned(change),
            landed: owned(landed),
        }
    }

    const TRACKED: &[&str] = &[
        "kernel/src/lib.rs",
        "kernel/src/table.rs",
        "scenario/src/lib.rs",
        "scenario/src/setup.rs",
        "other/src/lib.rs",
        "Cargo.lock",
    ];

    /// A check of `scenario`, whose closure includes `kernel`, and one of `other`.
    const SCENARIO: &[&str] = &["kernel/src", "scenario/src", "Cargo.lock"];
    const OTHER: &[&str] = &["other/src/lib.rs", "Cargo.lock"];

    fn both(sides: &Sides, inputs: &[&str]) -> bool {
        sides
            .at(TRACKED.iter().copied())
            .both(inputs.iter().copied())
    }

    #[test]
    fn a_check_runs_again_only_when_both_sides_touch_its_inputs() {
        // A kernel API change replayed over a new caller in `scenario`.
        let api = sides(&["kernel/src/table.rs"], &["scenario/src/setup.rs"]);
        assert!(both(&api, SCENARIO));
        assert!(!both(&api, OTHER));
        // Landed commits that touch only another package.
        let apart = sides(&["kernel/src/table.rs"], &["other/src/lib.rs"]);
        assert!(!both(&apart, SCENARIO));
        assert!(!both(&apart, OTHER));
        // A lock file both read.
        let lock = sides(&["kernel/src/table.rs"], &["Cargo.lock"]);
        assert!(both(&lock, SCENARIO));
    }

    #[test]
    fn a_deleted_file_touches_checks_that_read_beside_it() {
        // A landed commit deleted a kernel module the change may still use.
        let deleted = sides(&["scenario/src/setup.rs"], &["kernel/src/gone.rs"]);
        assert!(both(&deleted, SCENARIO));
        assert!(!both(&deleted, OTHER));
        // A whole directory gone: the nearest one left is the root, which every check reads.
        let tree = sides(&["other/src/lib.rs"], &["removed/src/lib.rs"]);
        assert!(both(&tree, OTHER));
    }
}
