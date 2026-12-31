//! Look at a family's newest listing before building a product to list the family afresh.
//!
//! A family whose listing reads a built product (`list_needs`, or `needs` without it) has to
//! build that product before it can be listed, and only the listing says which checks exist and
//! so which of them the result cache already answers. In the four days to 2026-12-17, about 44%
//! of the builds that landings made for such a family fed no check run: the gate built the
//! product, listed the family, and then answered every check from the cache or left it to the
//! candidate. So before it builds, the gate keys the family's newest listing at the tree as it
//! is now. When that listing's sources still hash as they did and every one of its checks has a
//! passing cached result, the gate takes those checks from it and neither builds nor lists.
//!
//! `ignite test` asks the same of the checks it names: in the week to 2026-12-18, agents' check
//! commands built about 170 core-hours of products for families they then answered from the
//! cache or did not run. A family whose named checks are all in its newest listing, each with a
//! passing cached result, is taken from that listing and builds nothing to be listed.
//!
//! Tip and release-train rounds do the same when a family's listing inputs (`sources` and any
//! `digest_inputs`) did not change since its newest listing, every required witness is still
//! present, and every runnable check already has a fresh passing verdict. A tip round also
//! keeps that listing under the tree's listing key so peer platforms reading foreign listings
//! do not wait on a build. Each build left out this way is recorded as `build-skipped`, so the
//! saving can be read in the build report.

use std::collections::{HashMap, HashSet};

use ignite_core::ids::{CheckName, InputHash};
use ignite_core::inputs;
use ignite_core::manifest::Adapter;
use ignite_core::protocol::hub::{CheckState, ListingKey};
use ignite_core::protocol::{Class, Outcome};

use super::super::listings::{Kept, Listing, Origin};
use super::{CheckRun, Checks, Context, Family, FamilyWork, OpenTree, Prepared, RunOptions};

impl Checks {
    /// Takes out of `among` each family [`Checks::answered_by_newest_listing`] answers, and
    /// returns their checks. A family `listed_anyway` names, such as one with a kept listing,
    /// costs no build to list and is left alone. `only` holds the checks a command named, when
    /// it names them. Each product an answered family would have built to be listed is
    /// recorded as a skipped build.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn answer_by_newest_listings(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &mut Vec<(&str, &Family)>,
        hashes: &HashMap<String, InputHash>,
        options: &RunOptions,
        run: &mut CheckRun,
        only: Option<&HashSet<CheckName>>,
        listed_anyway: impl Fn(&str) -> bool,
    ) -> Vec<Prepared> {
        // Reading and keying a large family's listing takes tens of seconds, so the families are
        // asked at once. Release train 32 (December 23) asked them one after another and
        // listed nothing for the first four and a half minutes of its first round.
        let asked: Vec<(&str, &Family)> = among
            .iter()
            .copied()
            .filter(|(name, _)| !listed_anyway(name))
            .collect();
        let found: HashMap<String, (Prepared, Kept)> = super::on_threads(asked, |family, _| {
            let found = self.answered_by_newest_listing(ctx, tree, family, options, only)?;
            Some((family.0.to_owned(), found))
        })
        .into_iter()
        .filter_map(|(found, _)| found)
        .collect();
        self.take_answered(
            ctx,
            tree,
            among,
            found,
            hashes,
            options,
            run,
            only.is_none(),
        )
    }

    /// Takes the families in `found` out of `among`, records what they did not build and, when
    /// `whole` says the round lists whole families, keeps their listings under the tree's keys.
    #[allow(clippy::too_many_arguments)]
    fn take_answered(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        among: &mut Vec<(&str, &Family)>,
        mut found: HashMap<String, (Prepared, Kept)>,
        hashes: &HashMap<String, InputHash>,
        options: &RunOptions,
        run: &mut CheckRun,
        whole: bool,
    ) -> Vec<Prepared> {
        let mut answered = Vec::new();
        among.retain(|&(name, family)| {
            let Some((prepared, kept)) = found.remove(name) else {
                return true;
            };
            let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
            self.record_skipped_builds(ctx, tree, name, needs, options);
            run.listings_kept += 1;
            if options.class == Class::Tip && whole {
                self.note_listed(name, &kept.checks);
                if let Some(hash) = hashes.get(name) {
                    self.keep(
                        ListingKey {
                            family: name.to_owned(),
                            hash: hash.clone(),
                        },
                        kept,
                    );
                }
            }
            answered.push(prepared);
            false
        });
        answered
    }

    /// The checks of `name` from its newest listing, when preparing it would otherwise build a
    /// product only to list them and that listing shows every runnable check already passed at
    /// its current inputs. `None` sends the family down the ordinary path: listed afresh,
    /// building what its listing needs.
    ///
    /// The newest listing may predate the change, so it is used only where a stale one cannot
    /// skip an affected or newly added check:
    ///
    /// - Its sources hash must match the tree: no check's own inputs, nor any file in a
    ///   directory holding one, has changed since it was made. An edited, added or deleted check
    ///   file therefore always lists afresh.
    /// - If any listed check carries a `digest`, the family must declare `digest_inputs` and
    ///   their hash must match the tree, so an edit that can change a digest always lists
    ///   afresh.
    /// - A whole `nextest` family without `only` relies on per-package reuse instead (which
    ///   hashes every package's own files, since `nextest` checks carry no per-check `inputs`).
    /// - A family with `list_inputs` under `zero_extra_builds` whose exact listing hash missed
    ///   had its `list_inputs` change, so it lists afresh when `only` is `None`, and always when
    ///   it says `list_inputs_complete`, since its sources hash then cannot show the change.
    /// - Every runnable check must have a passing cached result for its key at the tree (with
    ///   exact key match in release-train mode). One check left to run needs the product
    ///   anyway, and then listing afresh costs only the listing. With `only` (the checks
    ///   `ignite test` named), this holds for the family's named checks alone, and each of them
    ///   must be in the listing: a name it lacks may be a new check.
    /// - In a tip or train round without `only`, every required witness or open regression in
    ///   `tree.signals.required` for this family must still appear in the newest listing;
    ///   otherwise the round lists afresh to decide authoritatively whether it was deleted.
    /// - Families whose listing is a sample or a subset are left out: a family listed per stage
    ///   (`stage_history`), one the gate lists for the changed paths alone, and one whose
    ///   listing depends on the machine (`machine_relative`).
    pub(super) fn answered_by_newest_listing(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        options: &RunOptions,
        only: Option<&HashSet<CheckName>>,
    ) -> Option<(Prepared, Kept)> {
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        if options.rerun
            || needs.is_empty()
            || family.stage_history
            || family.machine_relative
            || tree.gate_paths.get(name).is_some()
            || (family.adapter == Adapter::Nextest && only.is_none())
            || (ctx.config.gate.zero_extra_builds
                && !family.list_inputs.is_empty()
                && (only.is_none() || family.list_inputs_complete))
            || needs
                .iter()
                .all(|product| ctx.builds.current(&tree.id, product, &[]))
        {
            return None;
        }
        let newest = self.latest_listing(name)?;
        let named: Option<HashSet<&CheckName>> =
            only.map(|only| only.iter().filter(|c| c.family() == name).collect());
        let prepared = self.validate_listing(
            ctx,
            tree,
            (name, family),
            options,
            named.as_ref(),
            &newest,
        )?;
        self.all_needed_checks_cached(
            ctx,
            tree,
            (name, family),
            &prepared,
            options,
            named.as_ref(),
        )
        .then_some((prepared, newest))
    }

    /// A changed source invalidates the whole listing. When a compiler observed the
    /// change, compare package hashes before building the whole workspace again.
    pub(super) fn relist_work<'a>(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &'a str,
        family: &'a Family,
        key: Option<ListingKey>,
        scope: Option<Vec<String>>,
    ) -> FamilyWork<'a> {
        // A costly family whose kept listing turned out stale is still listed only for the
        // groups of the named checks.
        let scope = scope.filter(|_| family.list_cpu_seconds.is_some());
        self.forget_groups(family, scope.as_deref(), key.as_ref());
        let reuse = if family.listing_uses_compile_inputs {
            self.reuse(ctx, tree, name, family)
        } else {
            None
        };
        FamilyWork {
            name,
            family,
            key,
            kept: None,
            scope,
            reuse,
        }
    }

    /// A tip round may find a listing made by another tree under its exact key. When the
    /// checks' own files differ, try the previous version before rebuilding. Require the same
    /// sources from both inventories so a changed set of input paths also forces discovery.
    pub(super) fn displaced_listing(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        options: &RunOptions,
        key: &ListingKey,
        sources: &InputHash,
    ) -> Option<Prepared> {
        let name = key.family.as_str();
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        if options.class != Class::Tip
            || options.rerun
            || family.adapter != Adapter::Jsonl
            || family.stage_history
            || family.machine_relative
            || needs.is_empty()
            || tree.gate_paths.get(name).is_some()
        {
            return None;
        }
        let kept: Kept = serde_json::from_str(&self.cache.previous_listing(key)?).ok()?;
        if &kept.sources != sources {
            return None;
        }
        let prepared = self.validate_listing(ctx, tree, (name, family), options, None, &kept)?;
        // A locally cached pass can outlive the hub's. Require a complete answer at the
        // exact keys the sweep will ask for. Selection and forced rechecks still run later.
        let keys: Vec<_> = prepared.keyed.iter().map(|k| k.key.clone()).collect();
        let hits = ctx.hub.lookup(&keys).ok()?;
        if hits.len() != keys.len()
            || !hits.iter().zip(&keys).all(|(hit, key)| {
                hit.as_ref()
                    .is_some_and(|h| h.key == *key && h.outcome == Outcome::Pass)
            })
        {
            return None;
        }
        self.note_listed(name, &kept.checks);
        self.keep(key.clone(), kept);
        self.record_skipped_builds(ctx, tree, name, needs, options);
        Some(prepared)
    }

    fn validate_listing(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        options: &RunOptions,
        named: Option<&HashSet<&CheckName>>,
        kept: &Kept,
    ) -> Option<Prepared> {
        // A sweep names each check it still owes, so both sides can hold hundreds of thousands of
        // names, and searching the listing for each name takes tens of billions of comparisons.
        // Until December 30, 2026 this did that. A sweep that day used one core for 20 minutes
        // after it reached a large family, started no check of it, and was ended by the daemon.
        let listed: HashSet<&CheckName> = kept.checks.iter().map(|l| &l.check).collect();
        if named.is_some_and(|named| named.is_empty() || !named.is_subset(&listed)) {
            return None;
        }
        if options.class == Class::Tip
            && named.is_none()
            && tree
                .signals
                .required
                .iter()
                .filter(|c| c.family() == name)
                .any(|c| !listed.contains(c))
        {
            return None;
        }
        if kept.checks.is_empty()
            || ctx.config.family_shares()
                && super::retirement::check(ctx, self, name, &kept.checks).is_err()
        {
            return None;
        }
        if kept.checks.iter().any(|c| c.digest.is_some()) {
            let current = Self::digest_inputs_hash(ctx, tree, family)?;
            if kept.digest_inputs.as_ref() != Some(&current) {
                return None;
            }
        }
        let listing = Listing {
            partial: false,
            checks: kept.checks.clone(),
            origin: Origin::Made { key: None },
            reads: kept.reads.clone(),
        };
        let (keyed, broken, sources) = self.key_listing(ctx, tree, (name, family), &listing, None);
        if !broken.is_empty() || sources.as_ref() != Some(&kept.sources) {
            return None;
        }
        Some(Prepared {
            family: name.to_owned(),
            keyed,
            broken,
        })
    }

    fn all_needed_checks_cached(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        prepared: &Prepared,
        options: &RunOptions,
        named: Option<&HashSet<&CheckName>>,
    ) -> bool {
        let hits = self.lookup(std::slice::from_ref(prepared), options);
        let train = options.class == Class::Tip && ctx.config.effective_train().is_some();
        let states = (options.class == Class::Tip && named.is_none())
            .then(|| self.check_states(name).ok())
            .flatten();
        let is_off = |check: &CheckName| -> bool {
            let Some(states) = states.as_ref() else {
                return false;
            };
            if states.get(check) != Some(&CheckState::Off) {
                return false;
            }
            !(train
                && !family.builds
                && (family.always
                    || ctx.config.rules.is_protected(check.as_str())
                    || tree.signals.required.contains(check)))
        };
        prepared
            .keyed
            .iter()
            .zip(&hits)
            .filter(|(keyed, _)| {
                named.is_none_or(|named| named.contains(&keyed.listed.check))
                    && (!train
                        || named.is_some()
                        || family.train_required()
                        || tree.signals.required.contains(&keyed.listed.check))
                    && !is_off(&keyed.listed.check)
            })
            .all(|(keyed, hit)| {
                hit.as_ref().is_some_and(|hit| {
                    hit.outcome == Outcome::Pass && (!train || hit.key == keyed.key)
                })
            })
    }

    /// The hash of a family's `digest_inputs` in `tree`, or `None` when the family declares
    /// none or they cannot be read.
    pub(crate) fn digest_inputs_hash(
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
    ) -> Option<InputHash> {
        if family.digest_inputs.is_empty() {
            return None;
        }
        let paths =
            inputs::resolve(&family.digest_inputs, None, &tree.graph, &tree.tracked).ok()?;
        let ids = if paths.is_empty() {
            Vec::new()
        } else {
            inputs::object_ids(ctx.git.as_ref(), &tree.path, &paths).ok()?
        };
        let mut ids = Self::listing_ids(ctx, tree, family, ids);
        ids.sort();
        Some(Self::sources_hash(&ids))
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;
    use std::sync::Arc;

    use ignite_core::ids::TreeId;

    use super::*;
    use crate::checks::adapters;
    use crate::checks::tests::tip_test_world;

    const CARDS: &str = r#"
[product.player]
build = "build-player"
inputs = ["src"]
outputs = ["out"]

[family.card]
stage = "gate"
cpu_minutes = 1.0
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["player"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]
"#;

    /// A sweep of deferred checks names every check it still owes. Comparing each name with each
    /// listed check takes 20 billion comparisons here, which outlasts the test runner's limit
    /// on a hung test.
    #[test]
    fn a_sweep_that_names_a_whole_large_family_does_not_search_the_listing_for_each_name() {
        const CHECKS: usize = 200_000;
        let (ctx, checks, ..) = tip_test_world(CARDS, &[], "");
        let (checks, tree) = checks.open(&ctx, &TreeId::new("tree-01").unwrap()).unwrap();
        let mut lines = String::new();
        for i in 0..CHECKS {
            writeln!(lines, r#"{{"check": "card:{i}"}}"#).unwrap();
        }
        let listed: Vec<_> = adapters::jsonl_list(&lines, "card")
            .into_iter()
            .map(Arc::new)
            .collect();
        let family = &checks.settings.manifest.families["card"].family;
        let options = RunOptions {
            class: Class::Tip,
            ..crate::checks::tests::options(false)
        };
        let listing = Listing {
            partial: false,
            checks: listed.clone(),
            origin: Origin::Made { key: None },
            reads: None,
        };
        let (.., sources) = checks.key_listing(&ctx, &tree, ("card", family), &listing, None);
        let kept = Kept {
            sources: sources.unwrap(),
            checks: listed,
            reads: None,
            packages: None,
            digest_inputs: None,
        };
        let validate = |named: &HashSet<&CheckName>| {
            checks.validate_listing(&ctx, &tree, ("card", family), &options, Some(named), &kept)
        };

        let mut named: HashSet<&CheckName> = kept.checks.iter().map(|l| &l.check).collect();
        assert_eq!(validate(&named).unwrap().keyed.len(), CHECKS);
        let new = CheckName::new("card:new").unwrap();
        named.insert(&new);
        assert!(validate(&named).is_none(), "the listing lacks a named check");
    }
}
