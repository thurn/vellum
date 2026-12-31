//! Which families `ignite test <names>` lists, found from the listings this machine keeps
//! before anything is built (see "ignite test" in `docs/ignite.md`).

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use ignite_core::inputs::path_matches;
use ignite_core::manifest::Family;
use ignite_core::protocol::client::{Exit, Reply};

use super::located;
use super::time_lines::Stopwatch;
use super::verbs::{changed_paths, matches};
use super::{CheckRun, Checks, OpenTree};
use crate::server::Context;

/// The refusal of `words`, which name no check, with why each cannot (`reasons`, empty when the
/// listings alone show it) and how checks are named.
fn no_match(all: &[(&str, &Family)], words: &[&str], reasons: &[String]) -> Reply {
    let names: Vec<&str> = all.iter().map(|(n, _)| *n).collect();
    let why = if reasons.is_empty() {
        String::new()
    } else {
        format!(
            "no listing on this machine holds it, and {}; `<family>:<name>` lists that family \
             afresh\n",
            reasons.join(", ")
        )
    };
    Reply::text(
        Exit::Usage,
        format!(
            "no check matches {}\n{why}checks are named <family>:<check> (families: {}); to run \
             one Rust test, use `cargo nextest run -p <crate> <name>` in the tree",
            words.join(", "),
            names.join(", ")
        ),
    )
}

/// The lines that name each family a failed build left unlisted and the words that matched no
/// check, which may name checks of those families.
pub(super) fn unlisted_lines(run: &CheckRun, unmatched: &[&str]) -> Vec<(String, String)> {
    let mut lines: Vec<(String, String)> = run
        .listing_build_failures
        .iter()
        .map(|failure| {
            (
                "UNLISTED".to_owned(),
                format!(
                    "{}: listing it needs {}, which failed to build",
                    failure.family, failure.product
                ),
            )
        })
        .collect();
    lines.extend(run.left_whole_line());
    if !unmatched.is_empty() {
        let next = if run.passed() {
            "nothing ran for them"
        } else {
            "fix the failure above and run them again"
        };
        lines.push((
            "unknown".to_owned(),
            format!("{} matched no listed check; {next}", unmatched.join(", ")),
        ));
    }
    lines
}

fn family_shaped(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A prefix followed by a single colon. A Rust path starts with a double colon.
fn qualified_prefix(word: &str) -> Option<&str> {
    let (prefix, rest) = word.split_once(':')?;
    (!rest.starts_with(':')).then_some(prefix)
}

/// The family of `checks` that `word` names by its `<family>:` prefix. Only that family can
/// hold a check such a word names, so it is never looked for in another.
pub(super) fn family_named<'a>(checks: &'a Checks, word: &str) -> Option<&'a str> {
    let prefix = qualified_prefix(word)?;
    checks.families().map(|(n, _)| n).find(|n| *n == prefix)
}

/// The family `word` names by itself: by its `<family>:` prefix, or as the path, with or without
/// a `::` test, of a file in the tree that the family's `names_files` matches. No other family
/// could hold such a path, so none is listed to look for it: in a cloud container, which keeps no
/// listings, `ignite test tools/tests/test_card_phrases.py` once built the client and the oracles.
pub(super) fn named_by<'a>(checks: &'a Checks, tree: &OpenTree, word: &str) -> Option<&'a str> {
    family_named(checks, word).or_else(|| {
        let file = word
            .split("::")
            .next()
            .filter(|f| tree.path.join(f).is_file())?;
        checks
            .families()
            .find(|(_, family)| family.names_files.iter().any(|p| path_matches(p, file)))
            .map(|(name, _)| name)
    })
}

/// Why a Rust or Python test name that no listing holds cannot name a check added since.
/// The last part of the name must appear in the tree (see [`ignite_git::tracked::mentions`]).
fn absent(tree: &OpenTree, word: &str) -> Option<String> {
    let last = located::test_name_tail(word)?;
    match ignite_git::tracked::mentions(&tree.path, last) {
        Ok(false) => Some(format!("no file in the tree holds {last}")),
        Ok(true) | Err(_) => None,
    }
}

/// The families `ignite test` lists, and what it left out.
#[derive(Debug, Default)]
pub(crate) struct TestFamilies<'a> {
    /// The families to list, sorted.
    pub families: Vec<&'a str>,
    /// The packages of a nextest family or possible groups of a JSONL family.
    pub scopes: BTreeMap<String, Vec<String>>,
    /// Families whose listing needs a product build, listed only when some name still matches
    /// no check once `families` are listed. Each is moved to `skipped` otherwise.
    pub deferred: Vec<&'a str>,
    /// The first word no listing held, which made `deferred` necessary.
    pub new_word: Option<String>,
    /// Each family left out because its listing needs a build and every name it matched was
    /// also matched by a family that is cheap to list, with the first such name.
    pub skipped: Vec<(&'a str, String)>,
    /// The deferred families left unlisted because a product that a family listed first needs
    /// failed to build (see [`TestFamilies::second_round`]).
    pub held: Vec<&'a str>,
}

impl<'a> TestFamilies<'a> {
    /// The deferred families to list once the cheap families are listed, or `None`.
    ///
    /// They are listed only when some bare word, one that names no family by its prefix, still
    /// matches no check (`bare_matched` is false). A prefixed word's family is listed first, so
    /// listing another cannot match it: an `ignite test` with one missing prefixed name used to
    /// list every deferred family for it. They are also listed only when
    /// no product that a family listed first needs failed to build (`failed_build`). A
    /// failed build leaves its family unlisted, so the words it would have matched match
    /// nothing, and listing every deferred family to look for them built the client, its test
    /// binaries and the scenario dump for a word that named a Rust test. On jarvis and multivac
    /// between 2026-12-09 and 2026-12-11, 61 such builds took 16,484 CPU-s, 9.8% of the build
    /// CPU of `ignite test`, and no check ran after any of them. The agent has to fix the build
    /// anyway, and then the words are looked up again. The `deferred` line names the families
    /// left out, and a word with a family's prefix lists that family at once.
    pub(crate) fn second_round(
        &mut self,
        bare_matched: bool,
        failed_build: bool,
    ) -> Option<Vec<&'a str>> {
        if self.deferred.is_empty() {
            None
        } else if bare_matched {
            self.skip_deferred();
            None
        } else if failed_build {
            self.held = std::mem::take(&mut self.deferred);
            None
        } else {
            Some(std::mem::take(&mut self.deferred))
        }
    }

    /// The `deferred` line, which names the families a failed build left unlisted
    /// ([`TestFamilies::second_round`]) and how to list one.
    pub(crate) fn held_line(&self) -> Option<(String, String)> {
        let first = self.held.first()?;
        let word = self.new_word.as_deref().unwrap_or("<name>");
        Some((
            "deferred".to_owned(),
            format!(
                "{} not listed while that build fails; `ignite test {first}:{word}` lists it now",
                self.held.join(", ")
            ),
        ))
    }

    /// Moves every deferred family to `skipped`, once the families listed first matched every
    /// name.
    fn skip_deferred(&mut self) {
        let deferred = std::mem::take(&mut self.deferred);
        let word = self.new_word.clone().unwrap_or_default();
        self.skipped
            .extend(deferred.into_iter().map(|name| (name, word.clone())));
        self.skipped.sort_unstable();
    }

    /// The `skipped` line, which names the families left out and how to run their checks.
    pub(crate) fn skipped_line(&self) -> Option<(String, String)> {
        let (first, word) = self.skipped.first()?;
        let names: Vec<&str> = self.skipped.iter().map(|(name, _)| *name).collect();
        Some((
            "skipped".to_owned(),
            format!(
                "{} also hold matching checks, but listing them needs a build; \
                 `ignite test {first}:{word}` runs them",
                names.join(", ")
            ),
        ))
    }
}

/// Whether listing `family` for the tree costs no product build of its own: its listing is kept
/// for the tree's inputs, its `list` needs no product, or it is a `nextest` family that can be
/// listed for some of its packages only.
fn cheap(family: &Family, kept: bool) -> bool {
    let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
    kept || needs.is_empty() || Checks::lists_packages(family)
}

/// Only explicitly qualified words can narrow discovery. A bare substring
/// could also match a check in a different group. For families that opt in,
/// retain the slash so that the adapter's current index can distinguish an
/// exact component from a possible prefix. A glob after the slash stays local.
pub(super) fn group_scopes(checks: &Checks, words: &[&str]) -> BTreeMap<String, Vec<String>> {
    group_scopes_within(checks, words, 16_384)
}

/// [`group_scopes`], with a family left out when its groups take more than `limit` bytes.
pub(super) fn group_scopes_within(
    checks: &Checks,
    words: &[&str],
    limit: usize,
) -> BTreeMap<String, Vec<String>> {
    let mut scopes = BTreeMap::new();
    for (name, _) in checks.families().filter(|(_, f)| !f.list_groups.is_empty()) {
        let mut groups = BTreeSet::new();
        for &word in words {
            let Some((prefix, rest)) = word.split_once(':') else {
                return BTreeMap::new();
            };
            if prefix != name {
                // A substring like `it:x` can also occur in `unit:x`.
                if prefix.contains(['*', '?']) || name.ends_with(prefix) {
                    groups.clear();
                    break;
                }
                continue;
            }
            let head = rest.split_inclusive('/').next().unwrap_or_default();
            let slug = head.trim_end_matches('/');
            if slug.is_empty() || slug.starts_with('-') || slug.contains(['*', '?', '[']) {
                groups.clear();
                break;
            }
            groups.insert(head.to_owned());
        }
        if !groups.is_empty() && groups.iter().map(String::len).sum::<usize>() <= limit {
            scopes.insert(name.to_owned(), groups.into_iter().collect());
        }
    }
    scopes
}

/// The families whose checks `words` could name, found without building anything. A word with
/// a known `<family>:` prefix names that family. An unknown family prefix is refused before
/// reading listings unless the caller asks for a substring search. Other words are looked up
/// in each family's kept listing for the tree's inputs, or in that family's newest listing
/// when there is none for these inputs. A change to a file many families read, such as one
/// card, leaves most of them
/// without a kept listing for the new inputs, and listing them all again builds every product;
/// a check is seldom added between two listings, so the newest one answers. The newest listing
/// may be one that is never kept for its inputs, such as one whose checks carry digests
/// ([`Checks::keep_names`]). A family never listed on this machine is listed. When no family
/// could hold a bare word, the reply says how checks are named.
///
/// A word that matches no listing may name a check added since, most often a test the branch
/// has just written, so every family without a kept listing for the tree's inputs is listed
/// too. Those of them whose listing needs a product build are `deferred`: the caller lists
/// them only when some word still matches nothing after the cheap families are listed. A new
/// test in one engine crate, `ignite test a_turn_past_small_does_not_narrow`, used to list all
/// 23 families: 1241 s, of which 888 s waited for the 3D client to build and 637 s for the
/// scenario dump, to run two tests that the Rust family's listing of the changed packages
/// found. When every family has a listing here and each word no listing holds cannot name a
/// check added since ([`absent`]), the words are refused before anything is listed.
///
/// A family whose listing needs a product build (see [`cheap`]) is left out when every bare
/// word it matches also matches a check of a family that is cheap to list, and so is a family
/// never listed whose listing needs a build, when every bare word matched such a family. After
/// a one-line change to the card Fork, `ignite test fork` matched one Rust test and the
/// recordings of Fork in two interface families of the game's 3D client, whose listing needs
/// that client built; it spent 24 to 55 minutes listing them on a loaded machine before it ran
/// the Rust test. Those families are named on the `skipped` line, and a word with their prefix
/// runs their checks.
///
/// When every bare word matched, a `nextest` family found through its newest listing alone is
/// listed for the packages that can hold the names. For a glob, the packages the branch changes
/// are included alongside the known matches ([`Checks::test_scope`]), less those that can hold
/// no match and mention no piece of any word; when source discovery cannot narrow the request,
/// all of them are.
///
/// Where the listings cannot say whether a `nextest` family holds a word (it was never listed
/// here, or a word is in no listing), the files that name each word say which of its packages
/// could ([`located`]). A family none of whose packages holds such a file is not listed, and
/// one whose packages do is listed in the first round, for those packages only where its `list`
/// says `{packages}`.
///
/// Steps of a second or more, such as reading a large family's newest listing, are recorded in
/// `run` for the `slow` line.
#[allow(clippy::too_many_lines)]
pub(crate) fn test_families<'a>(
    checks: &'a Checks,
    ctx: &Context,
    tree: &OpenTree,
    words: &[&str],
    all_matches: bool,
    run: &mut CheckRun,
) -> Result<TestFamilies<'a>, Reply> {
    if let Some(reply) = located::refusal(checks, tree, words) {
        return Err(reply);
    }
    let prefixed = |w: &str| named_by(checks, tree, w);
    let mut families: Vec<&str> = words.iter().filter_map(|w| prefixed(w)).collect();
    let bare: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| prefixed(w).is_none())
        .collect();
    // The packages that could hold what the words name, for each family a word names by its
    // prefix.
    let narrowed = || -> BTreeMap<String, Vec<String>> {
        checks
            .families()
            .filter(|(name, _)| words.iter().any(|w| prefixed(w) == Some(*name)))
            .filter_map(|(name, family)| {
                let scope = located::named_scope(checks, tree, (name, family), words)?;
                Some((name.to_owned(), scope))
            })
            .collect()
    };
    if bare.is_empty() {
        let mut scopes = group_scopes(checks, words);
        scopes.extend(narrowed());
        return Ok(TestFamilies {
            families,
            scopes,
            ..TestFamilies::default()
        });
    }
    let all: Vec<(&str, &Family)> = checks.families().collect();
    if !all_matches
        && let Some((word, prefix)) = bare.iter().find_map(|&word| {
            qualified_prefix(word)
                .filter(|prefix| family_shaped(prefix))
                .map(|prefix| (word, prefix))
        })
    {
        return Err(no_match(
            &all,
            &[word],
            &[format!("no family is named {prefix}")],
        ));
    }
    let reading = Stopwatch::start(ctx);
    let kept = checks.kept_listings(ctx, tree, &all);
    run.slow(ctx, "reading kept listings", reading);
    let mut found = vec![false; bare.len()];
    let mut found_cheap = vec![false; bare.len()];
    // Families without a kept listing for the tree's inputs, each with whether it is cheap.
    let mut not_current = Vec::new();
    // Families never listed here whose listing needs a build.
    let mut unknown_costly = Vec::new();
    // Whether some family has never been listed here, so no listing can say what it holds.
    let mut unlisted = false;
    // Each family whose listing needs a build, with the indexes of the words it matched.
    let mut costly: Vec<(&str, Vec<usize>)> = Vec::new();
    // The packages of the matching checks of each family found through its newest listing.
    let mut matched: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // The packages of each `nextest` family that hold a file naming a word, found only when a
    // family's listings cannot say (see `located`).
    let located = OnceCell::new();
    let locate = |run: &mut CheckRun| -> &BTreeMap<String, BTreeSet<String>> {
        located.get_or_init(|| {
            let searching = Stopwatch::start(ctx);
            let found = located::packages_naming(tree, &bare)
                .map_or_default(|naming| located::family_packages(checks, tree, &all, &naming));
            run.slow(ctx, "searching the tree for the names", searching);
            found
        })
    };
    // The packages to list each family that lists by package for, from `located`.
    let mut located_scopes: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for &(name, family) in &all {
        let is_kept = kept.contains_key(name);
        // Listing `client-completion` builds the client, and no card's name is in its names.
        if let Some(held) = &family.names_hold
            && !is_kept
            && !all_matches
            && !bare.iter().any(|word| word.contains(held.as_str()))
        {
            continue;
        }
        let is_cheap = cheap(family, is_kept);
        let listing = if let Some((_, listing)) = kept.get(name) {
            Arc::clone(listing)
        } else {
            not_current.push((name, family, is_cheap));
            let reading = Stopwatch::start(ctx);
            let latest = checks.latest_listing(name);
            run.slow(
                ctx,
                format!("reading the newest listing of {name}"),
                reading,
            );
            let Some(latest) = latest else {
                let held = locate(run).get(name);
                if held.is_some_and(BTreeSet::is_empty) {
                    // None of its packages holds a file that names a word.
                    continue;
                }
                unlisted = true;
                if let Some(held) = held
                    && Checks::lists_packages(family)
                {
                    located_scopes.insert(name.to_owned(), held.clone());
                    families.push(name);
                } else if is_cheap {
                    families.push(name);
                } else {
                    unknown_costly.push(name);
                }
                continue;
            };
            Arc::new(latest)
        };
        let hits: Vec<usize> = bare
            .iter()
            .enumerate()
            .filter(|(_, word)| {
                listing
                    .checks
                    .iter()
                    .any(|l| matches(word, l.check.as_str()))
            })
            .map(|(index, _)| index)
            .collect();
        if hits.is_empty() {
            continue;
        }
        for &index in &hits {
            found[index] = true;
            found_cheap[index] |= is_cheap;
        }
        if !is_kept && Checks::lists_packages(family) {
            let packages = listing
                .checks
                .iter()
                .filter(|l| bare.iter().any(|w| matches(w, l.check.as_str())))
                .filter_map(|l| l.package.clone());
            matched.insert(name.to_owned(), packages.collect());
        }
        if is_cheap {
            families.push(name);
        } else {
            costly.push((name, hits));
        }
    }
    let mut skipped = Vec::new();
    let mut deferred = Vec::new();
    let new_word = found
        .iter()
        .position(|&was| !was)
        .map(|index| bare[index].to_owned());
    if new_word.is_some() && !unlisted {
        let unheld: Vec<&str> = bare
            .iter()
            .zip(&found)
            .filter(|(_, was)| !**was)
            .map(|(word, _)| *word)
            .collect();
        let reading = Stopwatch::start(ctx);
        let reasons: Option<Vec<String>> = unheld.iter().map(|w| absent(tree, w)).collect();
        run.slow(ctx, "searching the tree for the names", reading);
        if let Some(reasons) = reasons {
            return Err(no_match(&all, &unheld, &reasons));
        }
    }
    if new_word.is_some() {
        // A word no listing holds may name a check added since to any family. The families
        // that are cheap to list are listed first; one whose listing needs a build waits for
        // them, unless a word only it matched needs it anyway.
        // A `nextest` family none of whose packages holds a file naming a word cannot hold a
        // check it names, and one whose packages do is listed for those packages first.
        for (name, family, is_cheap) in not_current {
            match locate(run).get(name) {
                Some(held) if held.is_empty() => {}
                Some(held) => {
                    if Checks::lists_packages(family) {
                        located_scopes.insert(name.to_owned(), held.clone());
                    }
                    families.push(name);
                }
                None if is_cheap => families.push(name),
                None => deferred.push(name),
            }
        }
        deferred.extend(unknown_costly);
        for (name, hits) in costly {
            if hits.iter().all(|&index| found_cheap[index]) {
                deferred.push(name);
            } else {
                families.push(name);
            }
        }
        // The packages a family's newest listing matched are kept only where the files that
        // name the words say which packages could hold the rest.
        let known = locate(run);
        matched.retain(|name, _| known.contains_key(name));
    } else {
        if found_cheap.contains(&false) {
            families.extend(unknown_costly);
        }
        for (name, hits) in costly {
            if hits.iter().all(|&index| found_cheap[index]) {
                skipped.push((name, bare[hits[0]].to_owned()));
            } else {
                families.push(name);
            }
        }
    }
    for (name, held) in located_scopes {
        matched.entry(name).or_default().extend(held);
    }
    // A family a word names by its prefix is not skipped, and is listed for the packages that
    // could hold any of the words (see `located::named_scope`).
    skipped.retain(|(name, _)| !words.iter().any(|w| prefixed(w) == Some(*name)));
    matched.retain(|name, packages| {
        !packages.is_empty() && !words.iter().any(|w| prefixed(w) == Some(name.as_str()))
    });
    let mut scopes = BTreeMap::new();
    let changed = OnceCell::new();
    let focused = bare
        .iter()
        .all(|word| located::test_name_tail(word).is_some());
    for (name, packages) in matched {
        let Some(family) = all
            .iter()
            .find_map(|&(own, family)| (own == name).then_some(family))
        else {
            continue;
        };
        // A library edit can require rebuilding a test that depends on it without adding
        // any matching test names in the library's own package.
        let held = located::named_scope(checks, tree, (&name, family), &bare);
        if focused && let Some(held) = held {
            scopes.insert(name, held);
        } else if let Ok(changed) = changed.get_or_init(|| changed_paths(checks, ctx, tree)) {
            let mut scope = Checks::test_scope(tree, &packages, changed);
            // A glob keeps each changed package that could hold a match.
            if let Some(held) = held
                && let Some(mentioning) = located::packages_mentioning(tree, &bare)
            {
                scope
                    .retain(|p| packages.contains(p) || held.contains(p) || mentioning.contains(p));
            }
            scopes.insert(name, scope);
        }
    }
    scopes.extend(narrowed());
    if families.is_empty() && deferred.is_empty() {
        return Err(no_match(&all, &bare, &[]));
    }
    families.sort_unstable();
    families.dedup();
    // A family a word names by its prefix, or one a word needs anyway, is listed first.
    deferred.sort_unstable();
    deferred.dedup();
    deferred.retain(|name| !families.contains(name));
    skipped.sort_unstable();
    Ok(TestFamilies {
        families,
        scopes,
        deferred,
        new_word,
        skipped,
        held: Vec::new(),
    })
}

/// A missing family in a repair command or a typo in `<family>:` would otherwise
/// make discovery build unrelated products to search for the word as a substring.
fn family_error(checks: &Checks, word: &str) -> Option<String> {
    let (name, whole) = match word.split_once(':') {
        Some((_, rest)) if rest.starts_with(':') => return None, // Rust path
        Some((prefix, rest)) => (prefix, rest.is_empty()),
        None => (word, false),
    };
    if checks.settings.declared.contains(name)
        || checks.settings.manifest.families.contains_key(name)
    {
        return (!checks.families().any(|(f, _)| f == name)).then(|| {
            format!("The {name} family is unavailable on this machine under the current policy.")
        });
    }
    if !whole || !family_shaped(name) {
        return None;
    }
    let available = checks
        .families()
        .map(|(f, _)| format!("{f}:"))
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!(
        "Unknown family `{name}`. Available family selectors are {available}."
    ))
}

type Selection = (Vec<String>, Vec<(String, String)>);

/// Scope whole family names before the express shortcut or listing discovery. Reading
/// the newest local listings can explain a name collision without building another product.
pub(super) fn selectors(
    checks: &Checks,
    words: &[&str],
    all_matches: bool,
) -> Result<Selection, Reply> {
    let mut hints = Vec::new();
    let mut names = Vec::new();
    let mut exact = BTreeSet::new();
    for &word in words {
        // A trailing colon normally anchors the match at the start of the check.
        // Use the same substring glob for discovery and the final check selection.
        if all_matches && word.strip_suffix(':').is_some_and(family_shaped) {
            names.push(format!("*{word}*"));
            continue;
        }
        if !all_matches && let Some(reason) = family_error(checks, word) {
            return Err(Reply::text(
                Exit::Usage,
                format!(
                    "{reason} Use `ignite test --all-matches {word}` to search for a substring."
                ),
            ));
        }
        if !all_matches && checks.settings.manifest.families.contains_key(word) {
            if exact.insert(word) {
                names.push(format!("{word}:"));
            }
        } else {
            names.push(word.to_owned());
        }
    }
    if !exact.is_empty() {
        let scoped = exact
            .iter()
            .map(|w| format!("{w}:"))
            .collect::<Vec<_>>()
            .join(" ");
        let search = exact.iter().copied().collect::<Vec<_>>().join(" ");
        hints.push(("scope".to_owned(), format!(
            "`ignite test {scoped}` selects the named families. Use `ignite test --all-matches {search}` for a substring search."
        )));
        let mut extra = Vec::new();
        let mut included = BTreeSet::<&String>::new();
        let mut products = BTreeSet::<&String>::new();
        for (name, family) in checks.families() {
            if exact.contains(name)
                || words
                    .iter()
                    .any(|w| w.split_once(':').is_some_and(|(f, _)| f == name))
            {
                included.extend(&family.needs);
                continue;
            }
            if exact.iter().any(|word| name.contains(word))
                || checks.latest_listing(name).is_some_and(|listing| {
                    listing
                        .checks
                        .iter()
                        .any(|c| exact.iter().any(|word| c.check.as_str().contains(word)))
                })
            {
                extra.push(name);
                products.extend(&family.needs);
            }
        }
        if !extra.is_empty() {
            let added = products
                .difference(&included)
                .map(|p| p.as_str())
                .collect::<Vec<_>>();
            hints.push((
                "extra".to_owned(),
                format!(
                    "A substring search also matches {}. The additional build products are {}.",
                    extra.join(", "),
                    if added.is_empty() {
                        "none".to_owned()
                    } else {
                        added.join(", ")
                    }
                ),
            ));
        }
    }
    Ok((names, hints))
}

/// Report what a substring selected after both rounds of listing, before the checks run. This
/// also covers names which were absent from the stored listings when the search began.
///
/// When the bare words matched checks in more than one family, a `narrow` line names each
/// family's checks alone (`<family>:*<word>*`) with the products it builds. A bare word searches
/// every family, so it builds the products of every family that holds a match. In the week to
/// 2026-12-17, local agent runs of `ignite test` whose bare words matched two or more families
/// spent 17.3 of their 30.1 core-hours outside the family that ran the most checks, mostly on
/// Rust and client test binaries (`rust-tests`, `client`, `client-tests`) that a narrower name
/// would not have built. The line comes before the run, so the next run of the loop can name
/// the one family it needs.
pub(super) fn selection_lines(
    checks: &Checks,
    words: &[&str],
    prepared: &[super::Prepared],
) -> Vec<(String, String)> {
    if words.iter().all(|w| w.contains(':')) {
        return Vec::new();
    }
    let names = prepared
        .iter()
        .filter(|p| !p.keyed.is_empty())
        .map(|p| p.family.as_str())
        .collect::<BTreeSet<_>>();
    if names.is_empty() {
        return Vec::new();
    }
    let products = checks
        .families()
        .filter(|(name, _)| names.contains(name))
        .flat_map(|(_, f)| f.needs.iter().map(String::as_str))
        .collect::<BTreeSet<_>>();
    let mut lines = vec![(
        "matched".to_owned(),
        format!(
            "The matching families are {}. Their build products are {}.",
            names.iter().copied().collect::<Vec<_>>().join(", "),
            if products.is_empty() {
                "none".to_owned()
            } else {
                products.into_iter().collect::<Vec<_>>().join(", ")
            }
        ),
    )];
    lines.extend(narrow_line(checks, words, prepared, &names));
    lines
}

/// The `narrow` line of [`selection_lines`]: for each matching family, the `ignite test` that
/// selects the checks the bare words matched in it alone, with that family's products. `None`
/// when one family matched, since the words then already build only its products.
fn narrow_line(
    checks: &Checks,
    words: &[&str],
    prepared: &[super::Prepared],
    names: &BTreeSet<&str>,
) -> Option<(String, String)> {
    if names.len() < 2 {
        return None;
    }
    let bare: Vec<&str> = words
        .iter()
        .copied()
        .filter(|w| {
            w.split_once(':')
                .is_none_or(|(family, _)| !checks.families().any(|(n, _)| n == family))
        })
        .collect();
    let mut commands = Vec::new();
    for (name, family) in checks.families().filter(|(n, _)| names.contains(n)) {
        let prefix = format!("{name}:");
        let held: Vec<String> = bare
            .iter()
            .filter(|w| {
                prepared.iter().filter(|p| p.family == name).any(|p| {
                    p.keyed.iter().any(|k| {
                        let check = k.listed.check.as_str();
                        check.starts_with(&prefix) && matches(w, check)
                    })
                })
            })
            .map(|w| format!("{prefix}*{w}*"))
            .collect();
        if held.is_empty() {
            continue;
        }
        let needs = if family.needs.is_empty() {
            "no build".to_owned()
        } else {
            family.needs.join(", ")
        };
        commands.push(format!("`ignite test {}` ({needs})", held.join(" ")));
    }
    (commands.len() >= 2).then(|| {
        (
            "narrow".to_owned(),
            format!(
                "Each family alone builds only its own products: {}.",
                commands.join(", ")
            ),
        )
    })
}
