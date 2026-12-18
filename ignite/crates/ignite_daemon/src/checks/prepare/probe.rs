//! The landing gate's look at a family's newest listing before it builds a product to list the
//! family afresh.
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
//! passing cached result, is taken from that listing and builds nothing to be listed. Each build
//! left out this way is recorded as `build-skipped`, so the saving can be read in the build
//! report.

use std::collections::HashSet;

use ignite_core::ids::CheckName;
use ignite_core::protocol::{Class, Outcome};

use super::super::listings::{Listing, Origin};
use super::{CheckRun, Checks, Context, Family, OpenTree, Prepared, RunOptions};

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
        options: &RunOptions,
        run: &mut CheckRun,
        only: Option<&HashSet<CheckName>>,
        listed_anyway: impl Fn(&str) -> bool,
    ) -> Vec<Prepared> {
        let mut answered = Vec::new();
        among.retain(|&(name, family)| {
            if listed_anyway(name) {
                return true;
            }
            match self.answered_by_newest_listing(ctx, tree, (name, family), options, only) {
                Some(prepared) => {
                    let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
                    self.record_skipped_builds(ctx, tree, name, needs, options);
                    run.listings_kept += 1;
                    answered.push(prepared);
                    false
                }
                None => true,
            }
        });
        answered
    }

    /// The checks of `name` from its newest listing, when the landing gate would otherwise build
    /// a product only to list them and that listing shows every check already passed at its
    /// current inputs. `None` sends the family down the ordinary path: listed afresh, building
    /// what its listing needs.
    ///
    /// The newest listing may predate the change, so it is used only where a stale one cannot
    /// make the gate run less than a fresh listing would:
    ///
    /// - Its sources hash must match the tree: no check's own inputs, nor any file in a
    ///   directory holding one, has changed since it was made. An edited, added or deleted check
    ///   file therefore always lists afresh.
    /// - Every check must have a passing cached result for its key at the tree. One check left
    ///   to run needs the product anyway, and then listing afresh costs only the listing. With
    ///   `only` (the checks `ignite test` named), this holds for the family's named checks
    ///   alone, and each of them must be in the listing: a name it lacks may be a new check.
    /// - Families whose listing is a sample or a subset are left out: a family listed per stage
    ///   (`stage_history`), one the gate lists for the changed paths alone, and one whose listing
    ///   depends on the machine (`machine_relative`). Their newest listing may hold fewer checks
    ///   than this gate's listing would.
    ///
    /// - A tip round lists afresh, since it shares its listings with other machines.
    ///
    /// The listing is not kept under the tree's listing key, nor counted as authoritative, so a
    /// later command that needs the family's exact checks, such as the candidate's tip round,
    /// still lists it afresh.
    pub(super) fn answered_by_newest_listing(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        options: &RunOptions,
        only: Option<&HashSet<CheckName>>,
    ) -> Option<Prepared> {
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        if options.rerun
            || options.class == Class::Tip
            || needs.is_empty()
            || family.stage_history
            || family.machine_relative
            || tree.gate_paths.get(name).is_some()
            || needs
                .iter()
                .all(|product| ctx.builds.current(&tree.id, product, &[]))
        {
            return None;
        }
        let newest = self.latest_listing(name)?;
        let named: Option<Vec<&CheckName>> =
            only.map(|only| only.iter().filter(|c| c.family() == name).collect());
        if named.as_ref().is_some_and(|named| {
            named.is_empty()
                || !named
                    .iter()
                    .all(|c| newest.checks.iter().any(|l| l.check == **c))
        }) {
            return None;
        }
        if newest.checks.is_empty()
            || ctx.config.family_shares()
                && super::retirement::check(self, name, &newest.checks).is_err()
        {
            return None;
        }
        let listing = Listing {
            partial: false,
            checks: newest.checks,
            origin: Origin::Made { key: None },
            reads: newest.reads,
        };
        let (keyed, broken, sources) = self.key_listing(ctx, tree, (name, family), &listing, None);
        if !broken.is_empty() || sources.as_ref() != Some(&newest.sources) {
            return None;
        }
        let prepared = Prepared {
            family: name.to_owned(),
            keyed,
            broken,
        };
        let hits = self.lookup(std::slice::from_ref(&prepared), options);
        prepared
            .keyed
            .iter()
            .zip(&hits)
            .filter(|(keyed, _)| {
                named
                    .as_ref()
                    .is_none_or(|named| named.contains(&&keyed.listed.check))
            })
            .all(|(_, hit)| hit.as_ref().is_some_and(|hit| hit.outcome == Outcome::Pass))
            .then_some(prepared)
    }
}
