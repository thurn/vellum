//! Running one family's checks in batches from one listing, for tip verification.
//!
//! [`Checks::run`] lists and keys the whole family each time it is called. A tip round runs a
//! family in batches, each about a minute of recorded cost, so that machines can share the
//! work, and listing a family of thousands of checks once per batch cost most of a round's
//! time. Here the tree is opened and the family listed and keyed once, and each batch runs from
//! that listing.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};

use ignite_core::ids::{CheckName, InputHash, TreeId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::ResultKey;
use ignite_core::traits::Error;

use super::{CheckRun, Checks, Keyed, Prepared, RunOptions, incomplete};
use crate::server::Context;

/// Limit how much compilation the first batch or family can start for its peers.
pub(super) const MAX_PREBUILD_PACKAGES: usize = 16;

/// A check that passed and the input hash it passed at.
pub type Pass = (CheckName, InputHash);

pub struct BatchCallbacks<'a> {
    /// Claims a batch immediately before it runs.
    pub claim: &'a dyn Fn(u32) -> bool,
    /// Extend the current claim to include the next batch for a shared build. The next
    /// batch still checks its own claim before running, after the first reports its results.
    pub pair: Option<&'a dyn Fn(u32, u32) -> bool>,
    /// Receives the exact result keys of failures after each batch.
    pub failed: &'a dyn Fn(&[ResultKey]),
    /// Receives each check that passed in a batch, with the input hash it passed at, after the
    /// batch, so a train round can post its passes before it ends.
    pub passed: &'a dyn Fn(&[Pass]),
    /// When raised (for example because a sibling family failed a required check), skips new
    /// builds and check runs in this family as well.
    pub stop: Option<&'a AtomicBool>,
}

impl Checks {
    /// Each family's `covered_by` from the manifest: the family whose checks find every fault
    /// its checks find. Tip verification runs only the covering family's check of a name both
    /// families list.
    pub(crate) fn covered_by(&self) -> &BTreeMap<String, String> {
        &self.settings.manifest.covered_by
    }

    /// The families declared `single_batch = true`, whose `run` command checks the whole
    /// family regardless of `{checks}` and therefore runs in one tip batch.
    pub(crate) fn single_batch(&self) -> BTreeSet<String> {
        self.settings
            .manifest
            .families
            .iter()
            .filter(|(_, declared)| declared.family.single_batch)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Each family's `tip_claim_seconds`, for the families that declare one.
    pub(crate) fn tip_claim_seconds(&self) -> BTreeMap<String, f64> {
        self.settings
            .manifest
            .families
            .iter()
            .filter_map(|(name, declared)| {
                Some((name.clone(), f64::from(declared.family.tip_claim_seconds?)))
            })
            .collect()
    }

    /// Only the first product of a nextest family selects the packages for its tests.
    pub(super) fn pair_product(&self, name: &str) -> Option<&str> {
        let manifest = &self.settings.manifest;
        let declared = manifest.families.get(name)?;
        let family = &declared.family;
        if family.adapter != ignite_core::manifest::Adapter::Nextest {
            return None;
        }
        let product = family.needs.first()?;
        manifest
            .products
            .get(product)
            .is_some_and(|p| p.build.split_whitespace().any(|arg| arg == "{packages}"))
            .then_some(product.as_str())
    }

    fn next_packages(
        &self,
        ctx: &Context,
        options: &RunOptions,
        names: &[CheckName],
        by_name: &HashMap<&CheckName, &Keyed>,
    ) -> Vec<String> {
        let keys: Vec<_> = names
            .iter()
            .filter_map(|n| by_name.get(n).copied())
            .collect();
        let hits = self.lookup_keyed(&keys, options);
        Self::pending_packages(
            ctx,
            options,
            keys.into_iter().zip(hits.iter().map(Option::as_ref)),
        )
    }

    /// Uncovered Cargo packages across `upcoming` uncached batches, beyond
    /// `current_packages` and already-current builds, up to `cap` total packages
    /// (including `current_packages`).
    #[allow(clippy::too_many_arguments)]
    fn prebuild_packages(
        &self,
        ctx: &Context,
        tree: &TreeId,
        product: &str,
        options: &RunOptions,
        current_packages: &[String],
        upcoming: &[(u32, Vec<CheckName>)],
        by_name: &HashMap<&CheckName, &Keyed>,
        cap: usize,
    ) -> Vec<String> {
        let mut covered: BTreeSet<String> = current_packages.iter().cloned().collect();
        if covered.len() >= cap {
            return Vec::new();
        }
        let mut extra = BTreeSet::new();
        for (_, next_names) in upcoming {
            if covered.len() >= cap {
                break;
            }
            let candidates: Vec<String> = self
                .next_packages(ctx, options, next_names, by_name)
                .into_iter()
                .filter(|pkg| !covered.contains(pkg))
                .collect();
            if candidates.is_empty() {
                continue;
            }
            if ctx.builds.current(tree, product, &candidates) {
                covered.extend(candidates);
                continue;
            }
            let room = cap - covered.len();
            for pkg in candidates.into_iter().take(room) {
                covered.insert(pkg.clone());
                extra.insert(pkg);
            }
        }
        extra.into_iter().collect()
    }

    /// Selects uncovered packages across `upcoming` uncached batches to pre-build with
    /// `batch`, pairing with `upcoming[0]` on the hub before staging them.
    #[allow(clippy::too_many_arguments)]
    fn next_batch_prebuild(
        &self,
        ctx: &Context,
        tree: &TreeId,
        product: &str,
        options: &RunOptions,
        batch: u32,
        names: &[CheckName],
        upcoming: &[(u32, Vec<CheckName>)],
        by_name: &HashMap<&CheckName, &Keyed>,
        pair: &dyn Fn(u32, u32) -> bool,
    ) -> Option<(u32, Vec<String>)> {
        let (next, _) = upcoming.first()?;
        let current_packages = self.next_packages(ctx, options, names, by_name);
        if current_packages.is_empty() || ctx.builds.current(tree, product, &current_packages) {
            return None;
        }
        let extra = self.prebuild_packages(
            ctx,
            tree,
            product,
            options,
            &current_packages,
            upcoming,
            by_name,
            MAX_PREBUILD_PACKAGES,
        );
        if !extra.is_empty() && pair(batch, *next) {
            Some((*next, extra))
        } else {
            None
        }
    }

    /// Runs `batches` of the family `family` in `tree`, listing and keying the family once.
    /// `claim` is asked right before each batch, with the batch's number, and a batch it
    /// refuses is skipped. Returns the run and how many batches ran.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn run_batches(
        &self,
        ctx: &Context,
        tree: &TreeId,
        family: &str,
        batches: &[(u32, Vec<CheckName>)],
        options: &RunOptions,
        callbacks: &BatchCallbacks<'_>,
    ) -> (CheckRun, usize) {
        let stopped = || {
            callbacks
                .stop
                .is_some_and(|stop| stop.load(Ordering::SeqCst))
        };
        let mut run = CheckRun::default();
        let families = HashSet::from([family]);
        let (checks, mut tree) =
            match self.open_scoped(ctx, tree, options.manifest_stage(), Some(&families)) {
                Ok(opened) => opened,
                Err(error) => {
                    for name in batches.iter().flat_map(|(_, names)| names) {
                        run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
                    }
                    return (run, 0);
                }
            };
        if stopped() {
            return (run, 0);
        }
        let only: HashSet<CheckName> = batches
            .iter()
            .flat_map(|(_, names)| names.iter().cloned())
            .collect();
        // A selected witness still has to be listed when history changes
        // between discovery and running a batch.
        tree.signals.required.extend(only.iter().cloned());
        let among: Vec<_> = checks.families().filter(|(n, _)| *n == family).collect();
        let mut scopes = checks.scopes_with(ctx, &BTreeMap::new(), only.iter(), options);
        // Use the same target union for discovery and every batch on this tree.
        // Otherwise discovery links every test harness before the first batch runs.
        if let std::collections::btree_map::Entry::Vacant(scope) = scopes.entry(family.to_owned())
            && let Some(package) = checks.select_batch_tests(&mut tree, family, only.iter())
        {
            scope.insert(vec![package]);
        }
        let prepared = checks.prepare_families(
            ctx,
            &tree,
            &among,
            options,
            &mut run,
            None,
            &scopes,
            Some(&only),
        );
        if stopped() || crate::steps::stop_requested() {
            return (run, 0);
        }
        let family_failed = run.incomplete_families.iter().any(|(f, _)| f == family);
        let keyed_by_name: HashMap<_, _> = prepared
            .iter()
            .flat_map(|p| &p.keyed)
            .map(|item| (&item.listed.check, item))
            .collect();
        let broken_by_name: HashMap<_, _> = prepared
            .iter()
            .flat_map(|p| &p.broken)
            .map(|failure| (&failure.check, failure))
            .collect();
        let pair_product = checks.pair_product(family);
        let pair = callbacks.pair.filter(|_| pair_product.is_some());
        let mut ran = 0;
        let mut paired = None;
        let mut consolidate = true;
        for (index, (batch, names)) in batches.iter().enumerate() {
            if stopped() {
                break;
            }
            if !(callbacks.claim)(*batch) {
                continue;
            }
            ran += 1;
            if family_failed {
                // The listing failed every try; the family's failure stands for its checks.
                continue;
            }
            let wanted = if prepared.is_empty() {
                Vec::new()
            } else {
                vec![select_batch_items(
                    family,
                    names,
                    &keyed_by_name,
                    &broken_by_name,
                    &mut run,
                )]
            };
            // Pre-build the union of uncovered packages across queued uncached batches (up to
            // `MAX_PREBUILD_PACKAGES`) once the next batch is paired, so one Cargo test build
            // covers later batches on this tree. Skip when this batch's packages are already
            // current or after a combined build failed to cover its extra packages.
            tree.next_packages.clear();
            let was_paired = paired.take_if(|b| *b == *batch).is_some();
            if !was_paired
                && consolidate
                && let Some(pair) = pair
                && let Some(product) = pair_product
                && wanted.first().is_some_and(|p| !p.keyed.is_empty())
                && !stopped()
                && let Some((next, extra)) = checks.next_batch_prebuild(
                    ctx,
                    &tree.id,
                    product,
                    options,
                    *batch,
                    names,
                    &batches[index + 1..],
                    &keyed_by_name,
                    pair,
                )
            {
                paired = Some(next);
                tree.next_packages = extra;
            }
            let previous_failures = run.failed_keys.len();
            let previous_outcomes = run.outcomes.len();
            checks.run_prepared_with_stop(ctx, &tree, wanted, options, &mut run, callbacks.stop);
            if !tree.next_packages.is_empty()
                && let Some(product) = pair_product
                && !ctx.builds.current(&tree.id, product, &tree.next_packages)
            {
                consolidate = false;
            }
            (callbacks.failed)(&run.failed_keys[previous_failures..]);
            (callbacks.passed)(&passes(&run, previous_outcomes));
        }
        (run, ran)
    }
}

/// Builds the `Prepared` slice for one batch from the family's listing, recording any
/// broken or missing checks as incomplete on `run`.
fn select_batch_items(
    family: &str,
    names: &[CheckName],
    keyed_by_name: &HashMap<&CheckName, &Keyed>,
    broken_by_name: &HashMap<&CheckName, &super::Failure>,
    run: &mut CheckRun,
) -> Prepared {
    let mut keyed = Vec::new();
    let mut broken = Vec::new();
    for name in names {
        if let Some(&item) = keyed_by_name.get(name) {
            keyed.push(item.clone());
        } else if let Some(&failure) = broken_by_name.get(name) {
            run.finish(&failure.check, Outcome::Incomplete, Some(failure.clone()));
            broken.push(failure.clone());
        } else {
            let error = Error::NotFound(format!("{name} is not listed by its family"));
            run.finish(name, Outcome::Incomplete, Some(incomplete(name, &error)));
        }
    }
    Prepared {
        family: family.to_owned(),
        keyed,
        broken,
    }
}

/// The checks that passed in `run` from its `from`th outcome on, with their verified hashes.
fn passes(run: &CheckRun, from: usize) -> Vec<Pass> {
    run.outcomes[from..]
        .iter()
        .filter(|(_, outcome)| *outcome == Outcome::Pass)
        .filter_map(|(check, _)| Some((check.clone(), run.input_hashes.get(check)?.clone())))
        .collect()
}
