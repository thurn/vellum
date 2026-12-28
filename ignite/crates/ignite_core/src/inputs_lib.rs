//! Which files of a package `crate-lib:` and `crate-build:` patterns leave out.

use std::collections::BTreeMap;

/// Package subdirectories that hold only test, benchmark or example targets.
const NON_LIB_DIRS: &[&str] = &["tests", "benches", "examples"];

/// The packages that `crate-lib:` and `crate-build:` patterns reach, each with whether its unit
/// test modules are read. They are when any `crate-lib:` pattern reaches the package.
#[derive(Debug, Default)]
pub(super) struct Libs(BTreeMap<String, bool>);

impl Libs {
    pub(super) fn add(&mut self, packages: Vec<String>, test_modules: bool) {
        for package in packages {
            *self.0.entry(package).or_default() |= test_modules;
        }
    }

    pub(super) fn contains(&self, package: &str) -> bool {
        self.0.contains_key(package)
    }

    pub(super) fn names(&self) -> impl Iterator<Item = &String> {
        self.0.keys()
    }

    /// Whether the patterns leave out `path`, a file of `package`, whose directory is `dir`. A
    /// path outside `dir` is not left out. This runs for each tracked file and package, so it
    /// builds no string.
    pub(super) fn leaves_out(&self, package: &str, dir: &str, path: &str) -> bool {
        let below = if dir.is_empty() {
            Some(path)
        } else {
            path.strip_prefix(dir)
                .and_then(|rest| rest.strip_prefix('/'))
        };
        let Some((top, rest)) = below.map(|below| below.split_once('/').unwrap_or((below, "")))
        else {
            return false;
        };
        NON_LIB_DIRS.contains(&top)
            || (top == "src" && self.0.get(package) == Some(&false) && is_test_module(rest))
    }
}

/// Whether `path`, relative to a package's `src/`, is named as a unit test module: a file
/// `tests.rs` or `*_tests.rs`, or anything in a directory `tests`. Only the name is looked at,
/// so a product that leaves these files out says that its build compiles none of them
/// (`skips_test_modules`).
fn is_test_module(path: &str) -> bool {
    let (dirs, file) = path.rsplit_once('/').unwrap_or(("", path));
    file == "tests.rs" || file.ends_with("_tests.rs") || dirs.split('/').any(|d| d == "tests")
}

#[cfg(test)]
#[path = "inputs_lib_tests.rs"]
mod tests;
