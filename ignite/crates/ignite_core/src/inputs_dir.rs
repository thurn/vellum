//! The packages of a directory that a product or family names with its `dir`.
//!
//! A directory is usually a workspace's home, the directory of its lock file, and then its
//! packages are that workspace's. A workspace can also hold packages under several
//! directories, each of them a product's or family's `dir`, with one lock file at its root.
//! Then a directory's packages are those of the workspace containing it whose own directory is
//! under it, and a build of the whole directory runs Cargo with `--workspace` and leaves out
//! every other package of the workspace.

use super::{CrateGraph, Package, is_within};

/// The packages a directory selects, and the other packages of their workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DirPackages<'a> {
    /// The packages of the directory, in the graph's order.
    pub members: Vec<&'a Package>,
    /// The names of the packages of the members' workspace outside the directory, in the
    /// graph's order. A build of every member passes each of them to Cargo's `--exclude`. Empty
    /// when the directory is a workspace's home.
    pub outside: Vec<String>,
}

impl CrateGraph {
    /// The packages of `dir`, a directory relative to the checkout's root: those whose
    /// workspace's home is `dir`, or when none is, those of the nearest workspace containing
    /// `dir` whose own directory is under `dir`. Nothing when no workspace is at or above `dir`.
    pub fn dir_packages(&self, dir: &str) -> DirPackages<'_> {
        let dir = dir.trim_end_matches('/');
        let members: Vec<&Package> = self
            .packages
            .iter()
            .filter(|p| p.workspace == dir)
            .collect();
        if !members.is_empty() {
            return DirPackages {
                members,
                outside: Vec::new(),
            };
        }
        let Some(home) = self
            .packages
            .iter()
            .map(|p| p.workspace.as_str())
            .filter(|home| is_within(dir, home))
            .max_by_key(|home| home.len())
        else {
            return DirPackages::default();
        };
        let (members, outside): (Vec<&Package>, Vec<&Package>) = self
            .packages
            .iter()
            .filter(|p| p.workspace == home)
            .partition(|p| is_within(&p.dir, dir));
        DirPackages {
            members,
            outside: outside.into_iter().map(|p| p.name.clone()).collect(),
        }
    }
}

impl Package {
    /// Every directory (or root-level file) holding this package's own sources: [`Self::dir`]
    /// followed by any external target directories in [`Self::target_dirs`].
    pub fn source_dirs(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.dir.as_str()).chain(self.target_dirs.iter().map(String::as_str))
    }

    /// Whether `path` lies inside this package's own directory or any of its external target
    /// directories.
    pub fn contains_path(&self, path: &str) -> bool {
        self.source_dirs()
            .any(|dir| !dir.is_empty() && is_within(path, dir))
    }
}

/// Normalizes slashes and `.` / `..` segments in `path` without touching the filesystem.
pub(super) fn clean_slashes(path: &str) -> String {
    let path = path.replace('\\', "/");
    let (prefix, rest) = if let Some(rest) = path.strip_prefix('/') {
        ("/", rest)
    } else if path.as_bytes().get(1..3) == Some(b":/") {
        (&path[..3], &path[3..])
    } else {
        ("", path.as_str())
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if !parts.is_empty() {
                    parts.pop();
                }
            }
            other => parts.push(other),
        }
    }
    format!("{prefix}{}", parts.join("/"))
}
