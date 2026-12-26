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
//! `checks/reach.rs` decides what a side touches, a path it deletes included.

use std::collections::{BTreeSet, HashSet};

use ignite_core::ids::CheckName;

use crate::checks::reach::{Side, keyed_inputs};
use crate::checks::{OpenTree, Prepared};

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
        Touching {
            change: Side::new(&self.change, &tracked),
            landed: Side::new(&self.landed, &tracked),
        }
    }

    /// Keeps, of the checks in `prepared` of the `whole` families that `named` does not name,
    /// only those whose inputs in `tree` both sides touch. The files `command_files` names for
    /// a family, the check manifests that hold its commands, count as inputs of each of its
    /// checks. Every manifest used to count, so a landed edit to any of them ran again every
    /// check the change touched, and built its packages again.
    pub(crate) fn narrow(
        &self,
        command_files: impl Fn(&str) -> BTreeSet<String>,
        tree: &OpenTree,
        prepared: &mut [Prepared],
        named: &[CheckName],
        whole: &[&str],
    ) {
        let touching = self.at(tree.tracked.iter().map(String::as_str));
        for listed in prepared {
            let manifests = command_files(&listed.family);
            listed.keyed.retain(|keyed| {
                let check = &keyed.listed.check;
                named.contains(check)
                    || !whole.contains(&check.family())
                    || touching
                        .both(keyed_inputs(keyed).chain(manifests.iter().map(String::as_str)))
            });
        }
    }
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
