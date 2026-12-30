//! Stage known program and package requests before family listing or execution
//! starts, so the first Cargo invocation can combine compatible subsets without waiting.

use std::collections::{BTreeMap, BTreeSet};

use ignite_core::protocol::hub::CachedResult;
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{BuildFor, PendingGuard};

use super::super::batches::MAX_PREBUILD_PACKAGES;
use super::super::builds_first::Expected;
use super::super::package_listings::Reuse;
use super::super::{Checks, Keyed, OpenTree, RunOptions, execute};
use super::FamilyWork;
use crate::server::Context;

pub(super) type FamilyItems = (String, Vec<(Keyed, Option<CachedResult>)>);

type Request = (String, Vec<String>, BuildFor);

impl Checks {
    /// A verb may pass a second selection to the daemon with a build. Keep each
    /// selection intact, since splitting one can change Cargo's feature resolution.
    /// Train batches have their own limit and claim checks in `next_batch_prebuild`.
    fn stage_families(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        options: &RunOptions,
        mut requests: Vec<Request>,
    ) -> PendingGuard {
        if matches!(options.class, Class::Agent | Class::Land) {
            let mut known = BTreeMap::<String, BTreeSet<String>>::new();
            requests.retain(|(product, packages, who)| {
                if packages.is_empty() {
                    return true;
                }
                if who
                    .family
                    .as_deref()
                    .and_then(|name| self.pair_product(name))
                    != Some(product)
                {
                    return false;
                }
                let set = known.entry(product.clone()).or_default();
                let added = packages.iter().filter(|p| !set.contains(*p)).count();
                if set.len() + added > MAX_PREBUILD_PACKAGES {
                    return false;
                }
                set.extend(packages.iter().cloned());
                true
            });
        }
        ctx.builds.stage_pending(&tree.id, &requests)
    }

    fn is_program(&self, product: &str) -> bool {
        self.settings
            .manifest
            .products
            .get(product)
            .is_some_and(|p| !p.programs.is_empty())
    }

    /// The gate can start whole listing products before it starts the listing
    /// threads. Stage those programs before either path asks for the first one.
    pub(super) fn stage_listing_programs(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        work: &[FamilyWork<'_>],
        options: &RunOptions,
    ) -> PendingGuard {
        let mut requests = Vec::new();
        for one in work {
            // A scoped request may use a cached partial listing.
            if one.kept.is_some()
                || one.reuse.is_some()
                || one.scope.is_some()
                || one.family.schedule_commit && options.verb == "native"
            {
                continue;
            }
            let needs = one.family.list_needs.as_ref().unwrap_or(&one.family.needs);
            for product in needs.iter().filter(|p| self.is_program(p)) {
                let who = execute::build_for(options, Some(one.name)).who;
                requests.push((product.clone(), Vec::new(), who));
            }
        }
        ctx.builds.stage_pending(&tree.id, &requests)
    }

    /// Says which of `work` a tip round is going to build to list, so that the builds with a
    /// later turn can wait for the others (see `builds_first`).
    pub(super) fn expect_listing_builds(
        &self,
        tree: &OpenTree,
        work: &[FamilyWork<'_>],
        options: &RunOptions,
    ) -> Expected<'_> {
        if options.class != Class::Tip {
            return Expected::default();
        }
        let building = work
            .iter()
            .filter(|one| one.kept.is_none() && !matches!(one.reuse, Some(Reuse::Whole(_))));
        self.expect_builds(
            &tree.id,
            building.map(|one| {
                let needs = one.family.list_needs.as_ref().unwrap_or(&one.family.needs);
                (one.name, needs.as_slice())
            }),
        )
    }

    /// Registers the package builds that `work` is already known to need for listing, before
    /// each family starts on its own thread.
    pub(super) fn stage_listing_builds(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        work: &[FamilyWork<'_>],
        options: &RunOptions,
    ) -> PendingGuard {
        let mut requests: Vec<Request> = Vec::new();
        for one in work {
            if one.family.schedule_commit && options.verb == "native" {
                continue;
            }
            let scope = match &one.reuse {
                Some(Reuse::Partial { changed, .. } | Reuse::Named { changed, .. }) => {
                    changed.as_slice()
                }
                None if one.kept.is_none() => match one.scope.as_deref() {
                    Some(scope) if !one.family.lists_none_of(scope, &tree.graph) => scope,
                    _ => continue,
                },
                Some(Reuse::Whole(_)) | None => continue,
            };
            if scope.is_empty() || !Self::lists_packages(one.family) {
                continue;
            }
            let packages = Self::selected(ctx, tree, one.family, scope);
            if packages.is_empty() {
                continue;
            }
            let needs = one.family.list_needs.as_ref().unwrap_or(&one.family.needs);
            let who = execute::build_for(options, Some(one.name)).who;
            for product in needs {
                requests.push((product.clone(), packages.clone(), who.clone()));
            }
        }
        self.stage_families(ctx, tree, options, requests)
    }

    pub(in crate::checks) fn pending_packages<'a>(
        ctx: &Context,
        options: &RunOptions,
        items: impl Iterator<Item = (&'a Keyed, Option<&'a CachedResult>)>,
    ) -> Vec<String> {
        let mut packages: Vec<String> = items
            .filter(|(keyed, hit)| pending(ctx, options, keyed, *hit))
            .filter_map(|(keyed, _)| keyed.listed.package.clone())
            .collect();
        packages.sort();
        packages.dedup();
        packages
    }

    /// Registers the builds that uncached checks across `families` are already known to
    /// need, before each family starts on its own thread.
    pub(in crate::checks) fn stage_execution_builds(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[FamilyItems],
        options: &RunOptions,
    ) -> PendingGuard {
        let mut requests: Vec<Request> = Vec::new();
        for (name, items) in families {
            let Some(declared) = self.settings.manifest.families.get(name) else {
                continue;
            };
            let family = &declared.family;
            if !family.gate_inputs_direct_nextest
                && family.needs.iter().any(|p| self.is_program(p))
                && items
                    .iter()
                    .any(|(key, hit)| pending(ctx, options, key, hit.as_ref()))
            {
                let who = execute::build_for(options, Some(name)).who;
                for product in family.needs.iter().filter(|p| self.is_program(p)) {
                    requests.push((product.clone(), Vec::new(), who.clone()));
                }
            }
            let packages = Self::pending_packages(
                ctx,
                options,
                items.iter().map(|(k, hit)| (k, hit.as_ref())),
            );
            if packages.is_empty() {
                continue;
            }
            let who = execute::build_for(options, Some(name)).who;
            for product in family.needs.iter().filter(|p| !self.is_program(p)) {
                requests.push((product.clone(), packages.clone(), who.clone()));
            }
        }
        self.stage_families(ctx, tree, options, requests)
    }
}

fn pending(ctx: &Context, options: &RunOptions, keyed: &Keyed, hit: Option<&CachedResult>) -> bool {
    let train = options.class == Class::Tip && ctx.config.effective_train().is_some();
    !hit.is_some_and(|hit| {
        (!train || hit.key == keyed.key)
            && (hit.outcome != Outcome::Fail || hit.machine == ctx.machine)
    })
}
