//! Reusing a focused test's or a previous gate's listing.
//!
//! Such a listing names none of the family's other tests, so it is not kept as the family's. A
//! focused test without a whole-family listing therefore invoked Cargo to list the same
//! packages for each new filter. A landing whose tip moved did the same on every pass.
//!
//! A cloud command can run in a separate process from the previous focused test. Keep the
//! test's listing locally, and a gate's in memory for its next pass. Focused tests also keep
//! individual package listings when Cargo proves that the selection uses workspace features.
//! A later selection lists only missing packages when they can use those same features.
//! Each caller keys the checks again and applies its own filters.

use super::super::{OpenTree, RunOptions, package_listings::join_scoped};
use super::{
    Arc, BTreeMap, CheckRun, Checks, Family, HashMap, InputHash, ListError, Listed, Listing,
    ListingKey, Origin, PoisonError, Reads, hash, inputs, observed, read_checks,
};
use crate::{build, server::Context};
use ignite_core::ids::TreeId;
use ignite_core::manifest::InputPattern;
use ignite_core::protocol::hub::RunStage;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::sync::Mutex;

/// The newest such listing of each family in each tree.
pub(in crate::checks) type ScopedListings = Mutex<HashMap<(TreeId, String), Scoped>>;

/// A listing of some packages and what it was made from.
#[derive(Clone, Serialize, Deserialize)]
pub(in crate::checks) struct Scoped {
    packages: Vec<String>,
    hash: InputHash,
    reads_hash: InputHash,
    #[serde(deserialize_with = "read_checks")]
    checks: Vec<Arc<Listed>>,
    reads: Reads,
}

/// Give the local listings of each tree and family their own inventory and retention limit.
fn focused(tree: &TreeId, name: &str, packages: &[String]) -> ListingKey {
    let packages: Vec<&str> = packages.iter().map(String::as_str).collect();
    ListingKey {
        family: format!(":focused:{tree}:{name}"),
        hash: hash::text_hash(&packages),
    }
}

/// Keep one current entry per package. A large selection cannot evict its own packages
/// through the database's per-family retention limit.
fn focused_package(tree: &TreeId, name: &str, package: &str) -> ListingKey {
    ListingKey {
        family: format!(":focused-package:{tree}:{name}:{package}"),
        hash: hash::text_hash(&[]),
    }
}

impl Checks {
    /// [`Checks::list`] for `scope`, or what a focused test or earlier gate listed for it.
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub(super) fn list_scope(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        options: &RunOptions,
        run: &mut CheckRun,
        key: ListingKey,
        scope: &[String],
    ) -> std::result::Result<Listing, ListError> {
        let listing_hash = key.hash.clone();
        let test = options.stage == RunStage::Agent && options.verb == "test";
        let remembers = (test || options.stage == RunStage::Gate)
            && !options.rerun
            && Self::lists_packages(family)
            && !family.machine_relative
            && !family.stage_history
            && family.digest_inputs.is_empty();
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        let selection = remembers
            .then(|| {
                let packages = Self::selected(ctx, tree, family, scope);
                if packages.is_empty() {
                    return None;
                }
                let products: Vec<_> = needs
                    .iter()
                    .map(|p| self.settings.manifest.products.get(p))
                    .collect();
                let declarations = serde_json::to_string(&products).ok()?;
                let inputs = if ctx.config.repository.release_family.as_deref() == Some(name)
                    && family.list_inputs.is_empty()
                {
                    self.release_listing_hash(ctx, tree, family, &packages)?
                } else {
                    listing_hash.clone()
                };
                let hash = hash::text_hash(&[inputs.as_str(), &declarations]);
                Some((packages, hash, declarations))
            })
            .flatten();
        if let Some((packages, hash, _)) = &selection
            && let Some(listing) = self.scoped_again(ctx, tree, name, needs, hash, packages)
        {
            run.listings_kept += 1;
            return Ok(listing);
        }
        let package_hash = selection.as_ref().and_then(|(_, _, declarations)| {
            // The product's comparison proves that both selections use the
            // workspace's features. Commands with their own feature options
            // cannot use that comparison.
            let product = self.settings.manifest.products.get(family.needs.first()?)?;
            let list = family.list.as_deref()?;
            if !test || !build::can_share_listing_packages(product, list) {
                return None;
            }
            Self::package_listing_hash(ctx, tree, &listing_hash, declarations)
        });
        let mut reused = Vec::new();
        let mut missing = Vec::new();
        if let (Some((packages, _, _)), Some(hash)) = (&selection, &package_hash) {
            for package in packages {
                if let Some(listing) =
                    self.focused_package_again(ctx, tree, name, needs, hash, package)
                {
                    reused.push(listing);
                } else {
                    missing.push(package.clone());
                }
            }
            // Removing packages can remove features they enable on shared dependencies.
            if !reused.is_empty()
                && !missing.is_empty()
                && Self::selected(ctx, tree, family, &missing) != missing
            {
                reused.clear();
            }
        }
        if !reused.is_empty() && missing.is_empty() {
            run.listings_kept += 1;
            return Ok(join_scoped(
                Listing {
                    partial: false,
                    checks: Vec::new(),
                    origin: Origin::Scoped,
                    reads: Some(Reads::default()),
                },
                reused,
            ));
        }
        let list_scope = if reused.is_empty() { scope } else { &missing };
        let listing = self.list(
            ctx,
            tree,
            name,
            family,
            options,
            run,
            Some(key.clone()),
            None,
            Some(list_scope),
        )?;
        let same_listing_inputs = selection.is_some()
            && self.listing_hashes(ctx, tree, &[(name, family)]).get(name) == Some(&listing_hash);
        let same_cargo_inputs = package_hash.as_ref().is_some_and(|hash| {
            selection.as_ref().is_some_and(|(_, _, declarations)| {
                Self::package_listing_hash(ctx, tree, &listing_hash, declarations).as_ref()
                    == Some(hash)
            })
        });
        if !reused.is_empty() && (!same_listing_inputs || !same_cargo_inputs) {
            // The narrower listing can no longer answer the original request.
            return self.list(
                ctx,
                tree,
                name,
                family,
                options,
                run,
                Some(key),
                None,
                Some(scope),
            );
        }

        // An edit during the listing must not be filed under the inputs from before it.
        if let Some((packages, hash, _)) = selection
            // Some of a package's binaries cannot answer the next request for it.
            && !tree.test_selections.contains_key(name)
            && !listing.partial
            && matches!(listing.origin, Origin::Scoped)
            && listing.checks.iter().all(|c| c.refused.is_none())
            && same_listing_inputs
            && let Some(reads) = &listing.reads
            && let Some(reads_hash) = Self::reads_hash(ctx, tree, reads)
        {
            let freshly_listed = if reused.is_empty() {
                &packages
            } else {
                &missing
            };
            if let Some(package_hash) = package_hash
                && same_cargo_inputs
                && listing.checks.iter().all(|check| {
                    check
                        .package
                        .as_ref()
                        .is_some_and(|package| freshly_listed.contains(package))
                })
            {
                for package in freshly_listed {
                    let scoped = Scoped {
                        packages: vec![package.clone()],
                        hash: package_hash.clone(),
                        reads_hash: reads_hash.clone(),
                        checks: listing
                            .checks
                            .iter()
                            .filter(|check| check.package.as_ref() == Some(package))
                            .cloned()
                            .collect(),
                        reads: reads.clone(),
                    };
                    if let Ok(text) = serde_json::to_string(&scoped) {
                        self.cache.store_narrowed_listing(
                            &focused_package(&tree.id, name, package),
                            &text,
                        );
                    }
                }
            }
            let scoped = Scoped {
                packages,
                hash,
                reads_hash,
                checks: listing.checks.clone(),
                reads: reads.clone(),
            };
            if test {
                if reused.is_empty()
                    && let Ok(text) = serde_json::to_string(&scoped)
                {
                    self.cache
                        .store_narrowed_listing(&focused(&tree.id, name, &scoped.packages), &text);
                }
            } else {
                self.scoped_listings
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert((tree.id.clone(), name.to_owned()), scoped);
            }
        }
        Ok(join_scoped(listing, reused))
    }

    fn package_listing_hash(
        ctx: &Context,
        tree: &OpenTree,
        listing: &InputHash,
        declarations: &str,
    ) -> Option<InputHash> {
        // Use whole lockfiles and manifests. A different selection can unify
        // features through a member outside the package's dependency closure.
        let files = build::resolution_files(&tree.tracked);
        let ids = inputs::object_ids(ctx.git.as_ref(), &tree.path, &files).ok()?;
        Some(hash::text_hash(&[
            listing.as_str(),
            declarations,
            Self::sources_hash(&ids).as_str(),
        ]))
    }

    fn focused_package_again(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        needs: &[String],
        hash: &InputHash,
        package: &str,
    ) -> Option<Listing> {
        let text = self
            .cache
            .narrowed_listing(&focused_package(&tree.id, name, package))?;
        let last: Scoped = serde_json::from_str(&text).ok()?;
        if last.packages != [package] || last.hash != *hash {
            return None;
        }
        Self::validate_scoped(ctx, tree, needs, last)
    }

    /// A release gate lists only the selected packages. A source edit in another
    /// member used to send the gate back to Cargo after a rebase, even when the
    /// selected binaries were current. Keep every explicit input and every member
    /// manifest, since another member can change feature resolution. The observed
    /// reads and the builds themselves are checked separately in `scoped_again`.
    fn release_listing_hash(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        family: &Family,
        packages: &[String],
    ) -> Option<InputHash> {
        let mut patterns = self.listing_patterns(family);
        patterns.retain(|pattern| !matches!(pattern, InputPattern::CrateClosure));
        patterns.extend(packages.iter().cloned().map(InputPattern::Crate));
        let mut paths = inputs::resolve(&patterns, None, &tree.graph, &tree.tracked).ok()?;
        let workspaces: HashSet<_> = tree
            .graph
            .packages
            .iter()
            .filter(|p| packages.contains(&p.name))
            .map(|p| &p.workspace)
            .collect();
        let manifests: HashSet<_> = tree
            .graph
            .packages
            .iter()
            .filter(|p| workspaces.contains(&p.workspace))
            .map(|p| format!("{}/Cargo.toml", p.dir))
            .collect();
        paths.extend(
            tree.tracked
                .iter()
                .filter(|path| manifests.contains(*path))
                .cloned(),
        );
        paths.sort();
        paths.dedup();
        let ids = inputs::object_ids(ctx.git.as_ref(), &tree.path, &paths).ok()?;
        Some(self.listing_hash(family, &ids))
    }

    fn scoped_again(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        needs: &[String],
        hash: &InputHash,
        packages: &[String],
    ) -> Option<Listing> {
        let matches = |last: &Scoped| last.packages == packages && last.hash == *hash;
        let previous = {
            let held = self.scoped_listings.lock();
            let held = held.unwrap_or_else(PoisonError::into_inner);
            held.get(&(tree.id.clone(), name.to_owned()))
                .filter(|last| matches(last))
                .cloned()
        };
        let last = previous.or_else(|| {
            let text = self
                .cache
                .narrowed_listing(&focused(&tree.id, name, packages))?;
            serde_json::from_str(&text).ok().filter(matches)
        })?;
        Self::validate_scoped(ctx, tree, needs, last)
    }

    fn validate_scoped(
        ctx: &Context,
        tree: &OpenTree,
        needs: &[String],
        last: Scoped,
    ) -> Option<Listing> {
        if Self::reads_hash(ctx, tree, &last.reads)? != last.reads_hash {
            return None;
        }
        // The checks' commands expect the build the listing would have made.
        super::super::products::all_current(ctx, tree, needs, &last.packages).then_some(Listing {
            partial: false,
            checks: last.checks,
            origin: Origin::Scoped,
            reads: Some(last.reads),
        })
    }

    /// The hash of every tracked file the listing's builds were observed to read. `None` when
    /// they could not be observed, so that the listing is not used again.
    fn reads_hash(ctx: &Context, tree: &OpenTree, reads: &Reads) -> Option<InputHash> {
        let reads: BTreeMap<_, _> = observed::tracked_only(reads, &tree.tracked);
        let paths = observed::every_path(&reads);
        let ids = inputs::object_ids(ctx.git.as_ref(), &tree.path, &paths).ok()?;
        Some(Self::sources_hash(&ids))
    }
}
