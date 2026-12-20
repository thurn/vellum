//! Stage known disjoint package build requests before concurrent family listing or execution
//! starts, so the first Cargo invocation can combine compatible subsets without waiting.

use ignite_core::protocol::hub::CachedResult;
use ignite_core::protocol::{Class, Outcome};
use ignite_core::traits::{BuildFor, PendingGuard};

use super::super::package_listings::Reuse;
use super::super::{Checks, Keyed, OpenTree, RunOptions, execute};
use super::FamilyWork;
use crate::server::Context;

pub(super) type FamilyItems = (String, Vec<(Keyed, Option<CachedResult>)>);

impl Checks {
    /// Registers the package builds that `work` is already known to need for listing, before
    /// each family starts on its own thread.
    pub(super) fn stage_listing_builds(
        ctx: &Context,
        tree: &OpenTree,
        work: &[FamilyWork<'_>],
        options: &RunOptions,
    ) -> PendingGuard {
        let mut requests: Vec<(String, Vec<String>, BuildFor)> = Vec::new();
        for one in work {
            if one.family.schedule_commit && options.verb == "native" {
                continue;
            }
            let scope = match &one.reuse {
                Some(Reuse::Partial { changed, .. }) => changed.as_slice(),
                None if one.kept.is_none() => match one.scope.as_deref() {
                    Some(scope) => scope,
                    None => continue,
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
        ctx.builds.stage_pending(&tree.id, &requests)
    }

    pub(in crate::checks) fn pending_packages<'a>(
        ctx: &Context,
        options: &RunOptions,
        items: impl Iterator<Item = (&'a Keyed, Option<&'a CachedResult>)>,
    ) -> Vec<String> {
        let train = options.class == Class::Tip && ctx.config.effective_train().is_some();
        let mut packages: Vec<String> = items
            .filter(|(keyed, hit)| {
                !hit.is_some_and(|hit| {
                    (!train || hit.key == keyed.key)
                        && (hit.outcome != Outcome::Fail || hit.machine == ctx.machine)
                })
            })
            .filter_map(|(keyed, _)| keyed.listed.package.clone())
            .collect();
        packages.sort();
        packages.dedup();
        packages
    }

    /// Registers the package builds that uncached checks across `families` are already known to
    /// need, before each family starts on its own thread.
    pub(super) fn stage_execution_builds(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        families: &[FamilyItems],
        options: &RunOptions,
    ) -> PendingGuard {
        let mut requests: Vec<(String, Vec<String>, BuildFor)> = Vec::new();
        for (name, items) in families {
            let Some(declared) = self.settings.manifest.families.get(name) else {
                continue;
            };
            let packages = Self::pending_packages(
                ctx,
                options,
                items.iter().map(|(k, hit)| (k, hit.as_ref())),
            );
            if packages.is_empty() {
                continue;
            }
            let who = execute::build_for(options, Some(name)).who;
            for product in &declared.family.needs {
                requests.push((product.clone(), packages.clone(), who.clone()));
            }
        }
        ctx.builds.stage_pending(&tree.id, &requests)
    }
}
