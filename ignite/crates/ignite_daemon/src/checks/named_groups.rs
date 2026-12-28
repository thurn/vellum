//! What `ignite test` lists of a family whose listing does its checks' work
//! (`list_cpu_seconds`) and can list some groups alone (`list_groups`).
//!
//! Five `ignite test` runs that agents started in the 24 hours to 1 PM Pacific on 2026-12-28
//! listed such a family whole, at 10,500 to 17,600 CPU seconds each. One unqualified name was
//! enough, because only names with a `<family>:` prefix chose groups. Now an unqualified name
//! lists the groups of the checks it matches in the family's newest listing, and one that
//! matches none lists nothing of the family. A qualified name that still needs the whole listing
//! says what it costs before the listing starts.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use ignite_core::inputs;

use super::named::{family_named, group_scopes};
use super::verbs::{changed_paths, matches};
use super::{CheckRun, Checks, OpenTree, Prepared, RunOptions};
use crate::server::Context;

/// The most groups of edited files a cost line suggests.
const SUGGESTED: usize = 8;

impl Checks {
    /// Lists `families` for `ignite test`, the costly ones only for the groups that `words`
    /// name, and adds to `hints` what [`Checks::narrow_costly`] says of the rest.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn prepare_named(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        words: &[&str],
        (mut families, mut scopes): (Vec<&str>, BTreeMap<String, Vec<String>>),
        options: &RunOptions,
        run: &mut CheckRun,
        hints: &mut Vec<(String, String)>,
    ) -> Vec<Prepared> {
        hints.extend(self.narrow_costly(ctx, tree, words, &mut families, &mut scopes, run));
        self.prepare_scoped(ctx, tree, &families, &scopes, options, run)
    }

    /// Narrows each costly family of `families` to the groups that `words` name, taking out
    /// one of which no word names a check, and returns a line for each that is still to be
    /// listed whole. A family with a listing kept for the tree's inputs costs nothing to list.
    fn narrow_costly(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        words: &[&str],
        families: &mut Vec<&str>,
        scopes: &mut BTreeMap<String, Vec<String>>,
        run: &mut CheckRun,
    ) -> Vec<(String, String)> {
        let mut lines = Vec::new();
        families.retain(|&wanted| {
            let Some((name, family)) = self.families().find(|(name, _)| *name == wanted) else {
                return true;
            };
            let Some(cpu_s) = family.list_cpu_seconds else {
                return true;
            };
            if family.list_groups.is_empty()
                || self
                    .kept_listings(ctx, tree, &[(name, family)])
                    .contains_key(name)
            {
                return true;
            }
            let own: Vec<&str> = words
                .iter()
                .copied()
                .filter(|word| family_named(self, word) == Some(name))
                .collect();
            let listed = self.latest_listing(name);
            let checks = listed.iter().flat_map(|listing| &listing.checks);
            let checks: Vec<&str> = checks.map(|listed| listed.check.as_str()).collect();
            let bare = words
                .iter()
                .filter(|word| family_named(self, word).is_none());
            let bare: Vec<&str> = bare.copied().collect();
            let mut asked = own.clone();
            asked.extend(
                checks
                    .iter()
                    .filter(|check| bare.iter().any(|word| matches(word, check))),
            );
            if asked.is_empty() {
                run.leave_whole(name);
                return false;
            }
            let groups = group_scopes(self, &asked)
                .remove(name)
                .filter(|_| own.iter().all(|word| names_one_group(word, &checks)));
            if let Some(groups) = groups {
                scopes.insert(name.to_owned(), groups);
            } else {
                scopes.remove(name);
                // A container that cannot list the family leaves it and says so.
                if !self.cannot_list_whole(ctx, name, family) {
                    let edited = self.edited_groups(ctx, tree, &family.gate_list_paths);
                    let line = cost_line(name, cpu_s, &edited);
                    crate::steps::step(&line);
                    lines.push(("cost".to_owned(), line));
                }
            }
            true
        });
        lines
    }

    /// The groups named after the files of `patterns` that the tree's branch edits.
    fn edited_groups(&self, ctx: &Context, tree: &OpenTree, patterns: &[String]) -> Vec<String> {
        let changed = changed_paths(self, ctx, tree).unwrap_or_default();
        let edited: BTreeSet<String> = changed
            .iter()
            .filter(|path| patterns.iter().any(|p| inputs::path_matches(p, path)))
            .filter(|path| tree.path.join(path).is_file())
            .filter_map(|path| Path::new(path).file_stem()?.to_str().map(str::to_owned))
            .collect();
        edited.into_iter().collect()
    }
}

/// Whether the group index can answer `word` alone: it names a group and a check in it, or the
/// one group of `checks`, a listing's check names, that starts as it does.
fn names_one_group(word: &str, checks: &[&str]) -> bool {
    let rest = word.split_once(':').map_or(word, |(_, rest)| rest);
    if rest.contains('/') {
        return true;
    }
    let groups: BTreeSet<&str> = checks
        .iter()
        .filter_map(|check| check.split_once(':')?.1.split('/').next())
        .filter(|group| group.starts_with(rest))
        .collect();
    groups.len() == 1 && groups.contains(rest)
}

/// What is printed before a family is listed whole.
fn cost_line(name: &str, cpu_s: u32, edited: &[String]) -> String {
    let next = if edited.is_empty() {
        format!(
            "`ignite test {name}:<group>/` lists one group alone; tip verification runs them all"
        )
    } else {
        let names: Vec<String> = edited
            .iter()
            .take(SUGGESTED)
            .map(|group| format!("{name}:{group}/"))
            .collect();
        let more = match edited.len().saturating_sub(SUGGESTED) {
            0 => String::new(),
            more => format!(" ({more} more groups)"),
        };
        format!(
            "For the files your branch edits, `ignite test {}` lists only theirs{more}",
            names.join(" ")
        )
    };
    format!(
        "listing all of {name} runs every one of its checks: about {} CPU-minutes. {next}",
        cpu_s.div_ceil(60)
    )
}
