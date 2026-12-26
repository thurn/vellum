//! Which packages of each `nextest` family could hold the tests `ignite test <names>` names, found
//! from the files of the tree that hold each name, before anything is listed or built (see
//! "ignite test" in `docs/ignite.md`).
//!
//! A Rust test is a function, so the file that defines it holds its name, and the test belongs to
//! the package whose directory holds that file. A family whose packages hold no such file cannot
//! hold the test, and a family that lists by package (`{packages}` in its `list`) need list only
//! the packages that do. Without this, a machine that had never listed the families listed each
//! of them whole to find five of Ignite's own tests: in a cloud container on 2026-12-11,
//! `ignite test` built the client's tests (917 s), the game's Rust tests (611 s) and the client
//! (244 s) before it ran the five tests, which took 2 s.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::manifest::{Adapter, Family};

use super::verbs::matches;
use super::{Checks, OpenTree};

/// The last part of `word` when it can only name a Rust test, or a `::` path to one: the text
/// that the file defining the test holds. `None` for any other word, such as a recording's name,
/// which may name a check made from data.
pub(super) fn test_name_tail(word: &str) -> Option<&str> {
    let path = word.strip_suffix("::").unwrap_or(word);
    let identifier = |part: &str| {
        part.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    if !path.split("::").all(identifier) {
        return None;
    }
    path.rsplit("::").next()
}

/// The packages of the tree that hold a file whose path or text holds some word's
/// [`test_name_tail`]. `None` when a word is not shaped like a test name, or git cannot search
/// the tree, so nothing can be said.
pub(super) fn packages_naming(tree: &OpenTree, words: &[&str]) -> Option<BTreeSet<String>> {
    let mut files: BTreeSet<String> = BTreeSet::new();
    for word in words {
        let tail = test_name_tail(word)?;
        files.extend(ignite_git::tracked::mentioning(&tree.path, tail).ok()?);
        // An integration test's binary is named after its file, which need not hold the name.
        files.extend(tree.tracked.iter().filter(|p| p.contains(tail)).cloned());
    }
    Some(packages_of(tree, &files))
}

/// The packages whose directories or external target directories hold `files`.
fn packages_of(tree: &OpenTree, files: &BTreeSet<String>) -> BTreeSet<String> {
    let packages = &tree.graph.packages;
    let mut found = BTreeSet::new();
    for file in files {
        if let Some(owner) = packages
            .iter()
            .filter(|p| within(file, &p.dir))
            .max_by_key(|p| p.dir.len())
        {
            found.insert(owner.name.clone());
        }
        for package in packages {
            if package.target_dirs.iter().any(|dir| within(file, dir)) {
                found.insert(package.name.clone());
            }
        }
    }
    found
}

/// For each `nextest` family of `all`, the packages it lists that are among `naming`: empty when
/// the family cannot hold a test the words name.
///
/// A family lists only the members of the workspace its products build in, though its crate
/// closure also holds the packages of other workspaces that those members depend on by path.
/// Counting those made `ignite test` of a name found in one of the game's card crates ask the
/// client's test build for `-p` that card crate, which the client depends on by path. Cargo
/// refused it as no member of the client's workspace, so the client tests asked for never ran.
pub(super) fn family_packages(
    checks: &Checks,
    tree: &OpenTree,
    all: &[(&str, &Family)],
    naming: &BTreeSet<String>,
) -> BTreeMap<String, BTreeSet<String>> {
    all.iter()
        .filter(|(_, family)| family.adapter == Adapter::Nextest)
        .map(|&(name, family)| {
            let patterns = checks.listing_patterns(family);
            let mut lists: BTreeSet<String> = checks
                .closure_packages(family, &patterns, &tree.graph)
                .into_iter()
                .collect();
            if let Some(selected) = family.list.as_deref().and_then(selected_packages) {
                lists.retain(|p| selected.contains(p));
            }
            let workspaces = product_dirs(checks, family);
            if !workspaces.is_empty() {
                lists.retain(|name| {
                    tree.graph
                        .packages
                        .iter()
                        .any(|p| p.name == *name && workspaces.contains(&p.workspace))
                });
            }
            let held = lists.intersection(naming).cloned().collect();
            (name.to_owned(), held)
        })
        .collect()
}

/// The packages to list the `nextest` family `name` for when `words` name checks of it by its
/// prefix (`<family>:*<name>*`), or `None` when it must be listed whole.
///
/// A word with a family's prefix used to list every package of the family that had changed
/// since its newest listing. After a tree moved to a newer base, or in a new cloud container,
/// that was most of the workspace: in the 24 hours to 10:30 AM Pacific on 2026-12-23, 176
/// builds that compiled the test programs of eight or more packages, nearly all to run a few
/// named tests, took 36 of the 56 core-hours of the agents' Rust test builds.
///
/// A check's name is `<package>::<binary>::<path>::<test>`. A word that spells out the package
/// names it. Any other word is cut at its wildcards and colons, and each piece lies within one
/// part of the name, so a package can hold a match only when every piece is in the path of one
/// of its files, in its manifest, or in the name of a function or module it defines. A file that
/// another package compiles through a `path` (`"../other/src/lib.rs"`) counts for both. The
/// packages of the newest listing's own matches are always included.
///
/// A macro can make test names (`fn $name`) from its arguments, or from a list that another
/// package or a build script holds. A package with such a macro can hold a match when any of
/// its files holds the piece, and always when this machine has no listing of the family. A test
/// newly added to a list outside the package is found once the family is listed whole.
///
/// `None` when a word names the whole family, holds a piece that is no identifier, or names a
/// check of the family that no package could hold, or when git cannot search the tree.
pub(super) fn named_scope(
    checks: &Checks,
    tree: &OpenTree,
    (name, family): (&str, &Family),
    words: &[&str],
) -> Option<Vec<String>> {
    if !Checks::lists_packages(family) {
        return None;
    }
    let every: BTreeSet<String> = tree.graph.packages.iter().map(|p| p.name.clone()).collect();
    let lists = |naming: &BTreeSet<String>| {
        family_packages(checks, tree, &[(name, family)], naming)
            .remove(name)
            .unwrap_or_default()
    };
    let own = lists(&every);
    let newest = checks.latest_listing(name);
    let mut testing: Option<Testing> = None;
    let mut scope = BTreeSet::new();
    for word in words {
        let body = match word.split_once(':') {
            Some((prefix, rest)) if prefix == name => Some(rest),
            Some((prefix, rest)) if !rest.starts_with(':') && !prefix.contains(['*', '?']) => {
                // Another family's check.
                continue;
            }
            _ => None,
        };
        if let Some(body) = body
            && let Some(head) = body.split(['*', '?']).next().filter(|h| !h.is_empty())
        {
            // The match starts where the package's name does.
            let named: BTreeSet<String> = match head.split_once(':') {
                Some((package, _)) => own.iter().filter(|p| *p == package).cloned().collect(),
                None => own
                    .iter()
                    .filter(|p| p.starts_with(head))
                    .cloned()
                    .collect(),
            };
            if named.is_empty() {
                return None;
            }
            scope.extend(named);
            continue;
        }
        let pieces: Vec<&str> = body
            .unwrap_or(word)
            .split(['*', '?', ':'])
            .filter(|piece| !piece.is_empty())
            .collect();
        let identifiers = pieces
            .iter()
            .all(|p| p.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
        // A word without the prefix may match the family's own name, and so every check.
        if pieces.is_empty()
            || !identifiers
            || body.is_none() && pieces.iter().any(|p| name.contains(p))
        {
            return None;
        }
        if testing.is_none() {
            testing = Some(Testing::read(tree)?);
        }
        let testing = testing.as_ref()?;
        let mut held = own.clone();
        for piece in pieces {
            let defining = testing.defining(tree, piece, newest.is_none())?;
            held.retain(|p| defining.contains(p));
        }
        if held.is_empty() && body.is_some() {
            return None;
        }
        scope.extend(held);
    }
    if let Some(newest) = newest {
        let matched = newest
            .checks
            .iter()
            .filter(|l| words.iter().any(|w| matches(w, l.check.as_str())))
            .filter_map(|l| l.package.clone())
            .collect();
        scope.extend(lists(&matched));
    }
    (!scope.is_empty()).then(|| scope.into_iter().collect())
}

/// The packages of a tree that hold Rust tests.
struct Testing {
    /// Every package with a file that holds a test attribute.
    all: BTreeSet<String>,
    /// Those whose macros make the names of tests.
    generated: BTreeSet<String>,
    borrowed: Vec<(String, String)>,
}

impl Testing {
    fn read(tree: &OpenTree) -> Option<Self> {
        // `#[test]`, or another crate's attribute such as `#[other::test]`.
        let tests: BTreeSet<String> = ignite_git::tracked::mentioning(&tree.path, "test]")
            .ok()?
            .into_iter()
            .collect();
        let macros = ignite_git::tracked::matching_lines(&tree.path, r"fn[[:space:]]+\$").ok()?;
        let generated = macros.into_iter().filter(|f| tests.contains(f)).collect();
        let borrowed = borrowed(tree)?;
        Some(Self {
            all: compiling(tree, &borrowed, &tests),
            generated: compiling(tree, &borrowed, &generated),
            borrowed,
        })
    }

    /// The packages with tests that can have `piece` in the name of one, with every package
    /// whose macros name tests when `unlisted`.
    fn defining(&self, tree: &OpenTree, piece: &str, unlisted: bool) -> Option<BTreeSet<String>> {
        let pattern = format!("(fn|mod)[[:space:]]+(r#)?[A-Za-z0-9_]*{piece}");
        let mut files: BTreeSet<String> = ignite_git::tracked::matching_lines(&tree.path, &pattern)
            .ok()?
            .into_iter()
            .collect();
        files.extend(tree.tracked.iter().filter(|p| p.contains(piece)).cloned());
        let mentioning: BTreeSet<String> = ignite_git::tracked::mentioning(&tree.path, piece)
            .ok()?
            .into_iter()
            .collect();
        // A test program may take its name from the manifest instead of its file.
        let manifests = mentioning.iter().filter(|p| p.ends_with("Cargo.toml"));
        files.extend(manifests.cloned());
        let mut found = compiling(tree, &self.borrowed, &files);
        found.retain(|p| self.all.contains(p));
        if unlisted {
            found.extend(self.generated.iter().cloned());
        } else {
            let loose = compiling(tree, &self.borrowed, &mentioning);
            found.extend(self.generated.intersection(&loose).cloned());
        }
        Some(found)
    }
}

/// Each directory whose Rust files a package outside it compiles, with that package: the
/// directory of every file that a target of its manifest or a `#[path]` attribute names through
/// `../`. The modules of such a file lie in the same directory.
fn borrowed(tree: &OpenTree) -> Option<Vec<(String, String)>> {
    let naming = ignite_git::tracked::matching_lines(
        &tree.path,
        r#"path[[:space:]]*=[[:space:]]*"(\.\./)+[^"]*\.rs""#,
    )
    .ok()?;
    let mut found = BTreeSet::new();
    for file in naming {
        let text = std::fs::read_to_string(tree.path.join(&file)).ok()?;
        let user = packages_of(tree, &BTreeSet::from([file.clone()]));
        for named in text.split('"').filter(|t| {
            let rust = std::path::Path::new(t)
                .extension()
                .is_some_and(|e| e == "rs");
            rust && t.starts_with("../")
        }) {
            let mut dir: Vec<&str> = file.split('/').collect();
            dir.pop();
            for part in named.split('/') {
                if part == ".." {
                    dir.pop();
                } else {
                    dir.push(part);
                }
            }
            dir.pop();
            found.extend(user.iter().map(|p| (dir.join("/"), p.clone())));
        }
    }
    Some(found.into_iter().collect())
}

/// The packages that compile any of `files`: those that hold one, and those that `borrowed`
/// says compile one of another package's.
fn compiling(
    tree: &OpenTree,
    borrowed: &[(String, String)],
    files: &BTreeSet<String>,
) -> BTreeSet<String> {
    let mut found = packages_of(tree, files);
    let users = borrowed
        .iter()
        .filter(|(dir, _)| files.iter().any(|f| within(f, dir)));
    found.extend(users.map(|(_, package)| package.clone()));
    found
}

/// The directories the products that listing `family` needs are built in: the workspaces whose
/// members its `list` can select. Empty when no such product names a directory.
fn product_dirs(checks: &Checks, family: &Family) -> BTreeSet<String> {
    let products = &checks.settings.manifest.products;
    family
        .list_needs
        .as_ref()
        .unwrap_or(&family.needs)
        .iter()
        .filter_map(|name| products.get(name)?.dir.clone())
        .collect()
}

/// The packages a `cargo nextest list` command selects with `-p` or `--package`, or `None` when
/// it selects none that way (it lists `{packages}`, the workspace, or the default members).
fn selected_packages(list: &str) -> Option<BTreeSet<String>> {
    let mut words = list.split_whitespace();
    let mut selected = BTreeSet::new();
    while let Some(word) = words.next() {
        match word {
            "{packages}" | "--workspace" | "--all" => return None,
            "-p" | "--package" => selected.extend(words.next().map(str::to_owned)),
            _ => {
                if let Some(package) = word.strip_prefix("--package=") {
                    selected.insert(package.to_owned());
                }
            }
        }
    }
    (!selected.is_empty()).then_some(selected)
}

/// Whether `path` is `dir` or lies below it; every path lies in the checkout's root, `""`.
fn within(path: &str, dir: &str) -> bool {
    dir.is_empty()
        || path == dir
        || path
            .strip_prefix(dir)
            .is_some_and(|rest| rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_nextest_list_command_selects_its_named_packages() {
        let some = selected_packages("cargo nextest list --locked -p a --package b --package=c");
        assert_eq!(
            some,
            Some(["a", "b", "c"].map(str::to_owned).into_iter().collect())
        );
        assert_eq!(selected_packages("cargo nextest list --workspace"), None);
        assert_eq!(selected_packages("cargo nextest list {packages}"), None);
        assert_eq!(selected_packages("cargo nextest list"), None);
    }
}
