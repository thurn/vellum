//! Whether a set of edited paths touches what a check reads, judged by the paths its result key
//! hashes. A replay asks it of both sides (see [`crate::land::both_sides`]), and the landing
//! gate of the change (see `unaffected.rs`).
//!
//! A deleted path is not among any input of the tree without it, though a check may have read
//! it before. It counts as touching every check that reads anything in the nearest directory
//! above it that the tree still holds: the directory where the deleted file sat beside the
//! files that used it.

use std::collections::HashSet;

use ignite_core::inputs::{UnchangedLocks, lock_file};

use super::Keyed;
use super::run_reads::RunReads;

/// The paths `keyed`'s result key hashes, with the files its kept read list adds. A check whose
/// run-time reads are unknown reads the root, so every path touches it.
pub(crate) fn keyed_inputs(keyed: &Keyed) -> impl Iterator<Item = &str> + Clone {
    let unknown = matches!(keyed.reads, RunReads::Unknown { .. });
    known_keyed_inputs(keyed).chain(unknown.then_some(""))
}

/// The explicitly hashed and recorded paths `keyed` reads, without the repository-root wildcard
/// added for unknown run-time reads. Used when deciding whether a `staging` commit invalidates an
/// in-flight recheck, so a check with unrecorded run-time reads is not aborted by unrelated
/// commits in other sets or crates.
pub(crate) fn known_keyed_inputs(keyed: &Keyed) -> impl Iterator<Item = &str> + Clone {
    let reads: &[String] = match &keyed.reads {
        RunReads::Known { added, .. } => added,
        _ => &[],
    };
    keyed
        .inputs
        .iter()
        .map(|(path, _)| path.as_str())
        .chain(reads.iter().map(String::as_str))
}

/// Edited paths, indexed for testing a check's inputs.
pub(crate) struct Side {
    /// Each path the side edits, with every directory above it ("" for the root): an input that
    /// is one of these is that file, or a directory holding it.
    reach: HashSet<String>,
    pub(crate) unchanged: UnchangedLocks,
    /// For each path the side deletes, the nearest directory above it that still holds a
    /// tracked file ("" for the root).
    near: HashSet<String>,
}

impl Side {
    /// The edited `paths`, measured against a tree whose tracked files are `tracked`.
    pub(crate) fn new(paths: &[String], tracked: &HashSet<&str>) -> Self {
        // The directories that hold a tracked file, which only a deletion needs.
        let dirs: HashSet<&str> = if paths.iter().any(|p| !tracked.contains(p.as_str())) {
            tracked.iter().flat_map(|path| above(path)).collect()
        } else {
            HashSet::new()
        };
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
        Self {
            reach,
            near,
            unchanged: UnchangedLocks::default(),
        }
    }

    /// Whether the side touches any of `inputs`, the files and directories a result key hashes.
    pub(crate) fn touches<'a>(&self, mut inputs: impl Iterator<Item = &'a str>) -> bool {
        inputs.any(|input| {
            let input = input.trim_end_matches('/');
            self.reach.contains(input)
                || lock_file(input).is_some_and(|file| {
                    self.reach.contains(file) && !self.unchanged.contains(input)
                })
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
