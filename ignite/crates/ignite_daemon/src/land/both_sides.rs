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

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ignite_core::ids::{CheckName, Commit};
use ignite_core::inputs::{UnchangedLocks, is_lock};
use ignite_core::traits::Git;

use crate::checks::reach::{Side, keyed_inputs};
use crate::checks::{OpenTree, Prepared};

/// The paths each side of a replay edits, by verdict: the change's own on the replayed commit,
/// and those the commits landed since its gated base edit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sides {
    pub change: Vec<String>,
    pub landed: Vec<String>,
    pub change_unchanged: UnchangedLocks,
    pub landed_unchanged: UnchangedLocks,
    /// The commit the gate passed on, when the landing knows it. The replayed commit differs from
    /// it only in `landed`.
    pub gated: Option<Commit>,
    /// The `[land.merge_additions] lint` families, when the replayed commit holds text merged
    /// from both sides' additions. Their checks of what both sides touch run again whether or
    /// not a gate input names them.
    pub linted: BTreeSet<String>,
}

impl Sides {
    /// Compare the result of the replay to the tip and to the actual gated
    /// tree. The original patch alone cannot say how concurrent edits merged.
    pub(super) fn compare_locks(
        &mut self,
        git: &dyn Git,
        tip: &Commit,
        gated: Option<&Commit>,
        replay: &Commit,
    ) {
        let compare = |paths: &[String], base: &Commit| {
            let mut same = UnchangedLocks::default();
            for path in paths.iter().filter(|p| is_lock(p)) {
                if let Ok(Some(old)) = git.read_file(base, path)
                    && let Ok(Some(new)) = git.read_file(replay, path)
                {
                    same.compare(path, &old, &new);
                }
            }
            same
        };
        self.change_unchanged = compare(&self.change, tip);
        self.landed_unchanged = gated.map_or_default(|head| compare(&self.landed, head));
        self.gated = gated.cloned();
    }

    /// Whether a landed commit edits a file below the directory of a package that the change
    /// edits. A path's package is the nearest directory above it whose `Cargo.toml` at `replay`
    /// declares one. This needs no checkout, unlike Cargo's metadata, so it does not see a target
    /// that compiles another package's source. A manifest that cannot be read counts as shared.
    pub(super) fn share_a_package(&self, git: &dyn Git, replay: &Commit) -> bool {
        let mut seen: HashSet<&str> = HashSet::new();
        for path in &self.change {
            let mut below = path.as_str();
            while let Some((dir, _)) = below.rsplit_once('/') {
                // Another path of the change already went up from here.
                if !seen.insert(dir) {
                    break;
                }
                let Ok(manifest) = git.read_file(replay, &format!("{dir}/Cargo.toml")) else {
                    return true;
                };
                if manifest.is_some_and(|text| text.lines().any(|l| l.trim() == "[package]")) {
                    let inside = |path: &String| {
                        path.strip_prefix(dir)
                            .is_some_and(|rest| rest.starts_with('/'))
                    };
                    if self.landed.iter().any(inside) {
                        return true;
                    }
                    break;
                }
                below = dir;
            }
        }
        false
    }

    /// The sides measured against a replayed tree whose tracked files are `tracked`.
    pub fn at<'a>(&self, tracked: impl IntoIterator<Item = &'a str>) -> Touching {
        let tracked: HashSet<&str> = tracked.into_iter().collect();
        let mut change = Side::new(&self.change, &tracked);
        change.unchanged = self.change_unchanged.clone();
        let mut landed = Side::new(&self.landed, &tracked);
        landed.unchanged = self.landed_unchanged.clone();
        Touching { change, landed }
    }

    /// Keeps, of the checks in `prepared` of the `whole` families that `named` does not name,
    /// only those whose inputs in `tree` both sides touch. The files `command_files` names for
    /// a family, the check manifests that hold its commands, count as inputs of each of its
    /// checks. Every manifest used to count, so a landed edit to any of them ran again every
    /// check the change touched, and built its packages again.
    pub(crate) fn narrow(
        &self,
        command_files: impl Fn(&str) -> BTreeSet<String>,
        triggers: &BTreeMap<&str, Vec<&str>>,
        tree: &OpenTree,
        prepared: &mut [Prepared],
        named: &[CheckName],
        whole: &[&str],
    ) {
        let touching = self.at(tree.tracked.iter().map(String::as_str));
        for listed in prepared {
            let manifests = command_files(&listed.family);
            let prefixes = triggers.get(listed.family.as_str());
            listed.keyed.retain(|keyed| {
                let check = &keyed.listed.check;
                if named.contains(check) || !whole.contains(&check.family()) {
                    return true;
                }
                let inputs = keyed_inputs(keyed).chain(manifests.iter().map(String::as_str));
                // Nobody has checked merged text, so its lint does not wait for a trigger.
                if self.linted.contains(check.family()) && touching.both(inputs.clone()) {
                    return true;
                }
                // A non-build family replays only explicit gate triggers. The trigger
                // proves the change side even if the listing omits the triggering file.
                if let Some(prefixes) = prefixes {
                    return prefixes.iter().any(|p| check.as_str().starts_with(p))
                        && touching.landed.touches(inputs);
                }
                touching.both(inputs)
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
            ..Sides::default()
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

    #[test]
    fn sides_share_a_package_only_when_both_edit_below_its_manifest() {
        let git = ignite_core::fakes::FakeGit::default();
        let replay = Commit::new("cccc").unwrap();
        git.set_file(&replay, "Cargo.toml", "[workspace]\n");
        git.set_file(&replay, "crates/Cargo.toml", "[workspace]\n");
        for package in ["text", "text_tests", "rules"] {
            git.set_file(
                &replay,
                &format!("crates/{package}/Cargo.toml"),
                "[package]\n",
            );
        }
        let share =
            |change: &[&str], landed: &[&str]| sides(change, landed).share_a_package(&git, &replay);
        assert!(share(
            &["docs/a.md", "crates/text/src/render/lead.rs"],
            &["crates/text/src/modify.rs"]
        ));
        assert!(!share(
            &["crates/text/src/lib.rs"],
            &["crates/rules/src/lib.rs", "crates/text_tests/src/lib.rs"]
        ));
        // Files of no package, such as documentation and a workspace's own manifest.
        assert!(!share(
            &["docs/a.md", "Cargo.toml", "crates/Cargo.toml"],
            &["docs/a.md", "crates/Cargo.toml"]
        ));
    }

    #[test]
    fn lock_inputs_compare_each_replay_side_to_the_merged_graph() {
        let git = ignite_core::fakes::FakeGit::default();
        let tip = Commit::new("aaaa").unwrap();
        let gated = Commit::new("bbbb").unwrap();
        let replay = Commit::new("cccc").unwrap();
        let lock = "version = 4\n[[package]]\nname = 'a'\nversion = '1.0.0'\n[[package]]\nname = 'b'\nversion = '1.0.0'";
        git.set_file(&tip, "Cargo.lock", &lock.replacen("1.0.0", "2.0.0", 1));
        git.set_file(&gated, "Cargo.lock", &lock.replace("1.0.0", "3.0.0"));
        git.set_file(&replay, "Cargo.lock", lock);
        let mut sides = Sides {
            change: vec!["Cargo.lock".to_owned()],
            landed: vec!["Cargo.lock".to_owned()],
            ..Sides::default()
        };
        sides.compare_locks(&git, &tip, Some(&gated), &replay);
        let touching = sides.at(["Cargo.lock"]);
        assert!(touching.both(["Cargo.lock//a"].into_iter()));
        assert!(!touching.both(["Cargo.lock//b"].into_iter()));
        assert!(touching.both(["Cargo.lock"].into_iter()));
        assert!(touching.both(["Cargo.lock//missing"].into_iter()));
    }
}
