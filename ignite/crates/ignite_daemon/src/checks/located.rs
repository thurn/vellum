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
use ignite_core::protocol::client::{Exit, Reply};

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

/// The packages that mention, in one file's path or text or across several, every piece that some
/// word of `words` is cut into at its wildcards and colons. A package left out cannot hold a test
/// that a word names unless a build script puts the name together. `None` when a word has no
/// piece or one that is no identifier, or git cannot search the tree, so nothing can be said.
pub(super) fn packages_mentioning(tree: &OpenTree, words: &[&str]) -> Option<BTreeSet<String>> {
    let borrowed = borrowed(tree)?;
    let mut found = BTreeSet::new();
    for word in words {
        let mut holding: Option<BTreeSet<String>> = None;
        for piece in word.split(['*', '?', ':']).filter(|p| !p.is_empty()) {
            if !piece.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return None;
            }
            let mut files: BTreeSet<String> = ignite_git::tracked::mentioning(&tree.path, piece)
                .ok()?
                .into_iter()
                .collect();
            files.extend(tree.tracked.iter().filter(|p| p.contains(piece)).cloned());
            let mut named = compiling(tree, &borrowed, &files);
            if let Some(holding) = &holding {
                named.retain(|p| holding.contains(p));
            }
            holding = Some(named);
        }
        found.extend(holding?);
    }
    Some(found)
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
/// A family lists only the packages its products build ([`product_members`]), though its crate
/// closure also holds the packages of other workspaces that those depend on by path.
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
            if let Some(selected) = product_members(checks, tree, family) {
                lists.retain(|name| selected.contains(name));
            }
            let held = lists.intersection(naming).cloned().collect();
            (name.to_owned(), held)
        })
        .collect()
}

/// The packages of `own`, the `family`'s, that could hold a check `word` names: none when the
/// word names no package that exists and no test could have its name, and `None` when that
/// cannot be told.
fn holders(
    tree: &OpenTree,
    family: &str,
    own: &BTreeSet<String>,
    testing: &mut Option<Testing>,
    word: &str,
) -> Option<BTreeSet<String>> {
    let body = word
        .split_once(':')
        .filter(|(prefix, _)| *prefix == family)
        .map(|(_, rest)| rest);
    // A Rust check is named `<package>::<binary>::<path>::<test>`, so a word without the prefix
    // that holds `/` or `.`, such as the path of another family's test file, names none.
    if body.is_none() && word.contains(['/', '.']) {
        return Some(BTreeSet::new());
    }
    if let Some(body) = body
        && let Some(head) = body.split(['*', '?']).next().filter(|h| !h.is_empty())
    {
        // The match starts where the package's name does.
        return Some(match head.split_once(':') {
            Some((package, _)) => own.iter().filter(|p| *p == package).cloned().collect(),
            None => own
                .iter()
                .filter(|p| p.starts_with(head))
                .cloned()
                .collect(),
        });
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
        || body.is_none() && pieces.iter().any(|p| family.contains(p))
    {
        return None;
    }
    if testing.is_none() {
        *testing = Some(Testing::read(tree, own)?);
    }
    let testing = testing.as_ref()?;
    let mut held = own.clone();
    let mut mentioned = own.clone();
    for piece in pieces {
        let (defining, mentioning) = testing.defining(tree, piece)?;
        held.retain(|p| defining.contains(p));
        mentioned.retain(|p| mentioning.contains(p));
    }
    Some(if held.is_empty() { mentioned } else { held })
}

/// The refusal of the words with a family's prefix that no package of the family could hold,
/// before the family is listed. Listing it whole to find that nothing matches builds every test
/// program: in the 24 hours to 12:35 PM Pacific on 2026-12-30, such words (a test of another
/// workspace, a card's name) each made a build of every card crate.
pub(super) fn refusal(checks: &Checks, tree: &OpenTree, words: &[&str]) -> Option<Reply> {
    let mut nowhere = Vec::new();
    for (name, family) in checks.families() {
        if !Checks::lists_packages(family) {
            continue;
        }
        let prefixed: Vec<&str> = words
            .iter()
            .copied()
            .filter(|w| {
                w.split_once(':')
                    .is_some_and(|(p, rest)| p == name && !rest.is_empty())
            })
            .collect();
        if prefixed.is_empty() {
            continue;
        }
        let newest = checks.latest_listing(name);
        let mut own = None;
        let mut testing = None;
        for word in prefixed {
            if newest
                .as_ref()
                .is_some_and(|l| l.checks.iter().any(|c| matches(word, c.check.as_str())))
            {
                continue;
            }
            let own = own.get_or_insert_with(|| {
                let every = tree.graph.packages.iter().map(|p| p.name.clone()).collect();
                family_packages(checks, tree, &[(name, family)], &every)
                    .remove(name)
                    .unwrap_or_default()
            });
            if holders(tree, name, own, &mut testing, word).is_some_and(|h| h.is_empty()) {
                nowhere.push(word);
            }
        }
    }
    (!nowhere.is_empty()).then(|| {
        Reply::text(
            Exit::Usage,
            format!(
                "no check matches {}\nno package of its family has a test or a file of tests \
                 that holds that name, so nothing was built; `<family>:` lists the whole family",
                nowhere.join(", ")
            ),
        )
    })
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
/// part of the name, so a package can hold a match only when every piece is in a name its
/// manifest gives, in the path of one of its files with tests, or in the name of a function or
/// module such a file defines. A file that another package compiles through a `path`
/// (`"../other/src/lib.rs"`) counts for both. The packages of the newest listing's own matches
/// are always included. When no package can hold a word by these rules, the packages with tests
/// that mention every piece anywhere are listed for it. A module of the library that holds no
/// test used to count, and so did a manifest that only depends on a package of that name.
///
/// A macro can make test names (`fn $name`) from its arguments, or from a list that another
/// package holds and passes to it (`other::list!(make_tests)`). Its package can hold a match
/// when the piece is in the file that defines the macro, in one that calls it, or in the text or
/// path of any file of that other package. A test whose name a build script puts together is
/// found once the family is listed whole. Such a package used to be listed for every name on a
/// machine with no listing of the family, which a cloud container never has, so one named test
/// compiled everything that the generated tests depend on.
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
        let held = holders(tree, name, &own, &mut testing, word)?;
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

/// The files and packages of a tree that hold Rust tests.
struct Testing {
    /// Every file that holds a test attribute, or calls a macro that writes one. The name of a
    /// test holds only its own function's name, the modules of its file and its file's path.
    files: BTreeSet<String>,
    /// Every package that compiles one of them.
    all: BTreeSet<String>,
    /// The macros that make the names of tests.
    generated: Vec<Generated>,
    borrowed: Vec<(String, String)>,
}

/// A macro that makes the names of tests.
struct Generated {
    /// The packages the tests are in.
    packages: BTreeSet<String>,
    /// The file that defines the macro and the files that call it or pass it to another macro.
    files: BTreeSet<String>,
    /// The packages whose macros can pass it the names.
    lists: BTreeSet<String>,
}

impl Testing {
    /// Reads the tests of `tree`, with the macros that write tests of the packages in `among`.
    fn read(tree: &OpenTree, among: &BTreeSet<String>) -> Option<Self> {
        // `#[test]`, or another crate's attribute such as `#[other::test]`.
        let mut files: BTreeSet<String> = ignite_git::tracked::mentioning(&tree.path, "test]")
            .ok()?
            .into_iter()
            .collect();
        let borrowed = borrowed(tree)?;
        let macros = ignite_git::tracked::mentioning(&tree.path, "macro_rules!").ok()?;
        let mut generated = Vec::new();
        for file in macros
            .into_iter()
            .filter(|f| files.contains(f))
            .collect::<Vec<_>>()
        {
            let text = std::fs::read_to_string(tree.path.join(&file)).ok()?;
            let own = compiling(tree, &borrowed, &BTreeSet::from([file.clone()]));
            if own.is_disjoint(among) {
                continue;
            }
            let packages = tree.graph.packages.iter().filter(|p| own.contains(&p.name));
            let mut dirs: Vec<&str> = packages
                .flat_map(ignite_core::inputs::Package::source_dirs)
                .collect();
            let shared = borrowed.iter().filter(|(_, user)| own.contains(user));
            dirs.extend(shared.map(|(dir, _)| dir.as_str()));
            for (name, body) in test_macros(&text) {
                let mut callers = BTreeSet::from([file.clone()]);
                let found = ignite_git::tracked::mentioning(&tree.path, name).ok()?;
                for caller in found
                    .into_iter()
                    .filter(|f| dirs.iter().any(|dir| within(f, dir)))
                {
                    let text = std::fs::read(tree.path.join(&caller)).ok()?;
                    if uses_macro(&String::from_utf8_lossy(&text), name) {
                        callers.insert(caller);
                    }
                }
                if makes_names(body) {
                    let mut lists = BTreeSet::new();
                    for caller in &callers {
                        let text = std::fs::read_to_string(tree.path.join(caller)).ok()?;
                        lists.extend(macro_packages(tree, &text));
                    }
                    generated.push(Generated {
                        packages: compiling(tree, &borrowed, &callers),
                        files: callers.clone(),
                        lists,
                    });
                }
                files.extend(callers);
            }
        }
        Some(Self {
            all: compiling(tree, &borrowed, &files),
            files,
            generated,
            borrowed,
        })
    }

    /// The packages with tests that can have `piece` in the name of one, and those with tests
    /// that hold it in any file's text or path.
    fn defining(
        &self,
        tree: &OpenTree,
        piece: &str,
    ) -> Option<(BTreeSet<String>, BTreeSet<String>)> {
        let matching = |pattern: &str| ignite_git::tracked::matching_lines(&tree.path, pattern);
        let named: BTreeSet<String> = tree
            .tracked
            .iter()
            .filter(|p| p.contains(piece))
            .cloned()
            .collect();
        let mut files = named.clone();
        files.retain(|f| self.files.contains(f));
        let pattern = format!("(fn|mod)[[:space:]]+(r#)?[A-Za-z0-9_]*{piece}");
        for file in matching(&pattern).ok()? {
            // A module declared here can have its tests in a file with another name.
            let renamed = || {
                let text = std::fs::read_to_string(tree.path.join(&file));
                text.map_or(true, |text| text.contains("#[path"))
            };
            if self.files.contains(&file) || renamed() {
                files.insert(file);
            }
        }
        // A package or test program may take its name from the manifest instead of its directory
        // or file. A manifest that only depends on a package of that name says nothing.
        let pattern = format!("name[[:space:]]*=[[:space:]]*[\"'][^\"']*{piece}");
        let manifests = matching(&pattern).ok()?.into_iter();
        files.extend(manifests.filter(|p| p.ends_with("Cargo.toml")));
        let mut found = compiling(tree, &self.borrowed, &files);
        found.retain(|p| self.all.contains(p));
        // A list can be a directory of files, each named after the test it makes.
        let mut mentioning = named;
        mentioning.extend(ignite_git::tracked::mentioning(&tree.path, piece).ok()?);
        let mut holding = compiling(tree, &self.borrowed, &mentioning);
        for made in &self.generated {
            if !made.files.is_disjoint(&mentioning) || !made.lists.is_disjoint(&holding) {
                found.extend(made.packages.iter().cloned());
            }
        }
        holding.retain(|p| self.all.contains(p));
        Some((found, holding))
    }
}

/// The macros that `text`, a Rust file, defines and that write tests, each with its text up to
/// the first line that starts with its closing bracket.
fn test_macros(text: &str) -> Vec<(&str, &str)> {
    let defined = text.split("macro_rules!").skip(1);
    defined
        .filter_map(|rest| {
            let rest = rest.trim_start();
            let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_')?;
            let body = rest.find("\n}").map_or(rest, |close| &rest[..close]);
            (end > 0 && body.contains("test]")).then_some((&rest[..end], body))
        })
        .collect()
}

/// Whether `text`, a Rust file, calls the macro `name` (`name!`) or passes its name to another
/// (`other::list!(name)`).
fn uses_macro(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(at, _)| {
        let before = &text[..at];
        let after = &text[at + name.len()..];
        let whole = !before.ends_with(|c: char| c.is_alphanumeric() || c == '_');
        let path = before.trim_end_matches(|c: char| c.is_alphanumeric() || c == '_' || c == ':');
        let argument = path.trim_end().ends_with(['(', '{', '[', ','])
            && after.trim_start().starts_with([')', '}', ']', ',']);
        whole && (after.starts_with('!') || argument)
    })
}

/// Whether a macro names a function by one of its arguments (`fn $name`).
fn makes_names(body: &str) -> bool {
    body.split("fn")
        .skip(1)
        .any(|rest| rest.starts_with(char::is_whitespace) && rest.trim_start().starts_with('$'))
}

/// The packages of the tree whose macros `text`, a Rust file, calls by path
/// (`other::list!(make_tests)`).
fn macro_packages(tree: &OpenTree, text: &str) -> BTreeSet<String> {
    let calls = |name: &str| {
        let start = format!("{}::", name.replace('-', "_"));
        text.match_indices(&start).any(|(at, _)| {
            let whole = !text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_');
            let path = text[at + start.len()..]
                .trim_start_matches(|c: char| c.is_alphanumeric() || c == '_' || c == ':');
            whole && path.starts_with('!')
        })
    };
    let packages = tree.graph.packages.iter();
    packages
        .filter(|p| calls(&p.name))
        .map(|p| p.name.clone())
        .collect()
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

/// The packages that `list` of `family` can select: those of the directories that the products
/// it needs are built in ([`ignite_core::inputs::CrateGraph::dir_packages`]), less the ones each
/// product leaves out. `None` when no such product names a directory that holds packages.
///
/// Several products can build parts of one Cargo workspace, whose home is then a directory above
/// theirs. A package's directory therefore decides, not its workspace. Comparing the workspace
/// found no package for any name in such a repository, so every named test listed, and compiled,
/// its family whole.
fn product_members(checks: &Checks, tree: &OpenTree, family: &Family) -> Option<BTreeSet<String>> {
    let products = &checks.settings.manifest.products;
    let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
    let mut found = BTreeSet::new();
    for product in needs.iter().filter_map(|name| products.get(name)) {
        let Some(dir) = &product.dir else {
            continue;
        };
        let members = tree.graph.dir_packages(dir).members.into_iter();
        let built = members.filter(|p| !product.exclude.contains(&p.name));
        found.extend(built.map(|p| p.name.clone()));
    }
    (!found.is_empty()).then_some(found)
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
