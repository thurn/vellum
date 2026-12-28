//! Reusing a focused test's or a previous gate's listing.
//!
//! Such a listing names none of the family's other tests, so it is not kept as the family's. A
//! focused test without a whole-family listing therefore invoked Cargo to list the same
//! packages for each new filter. A landing whose tip moved did the same on every pass.
//!
//! A cloud command can run in a separate process from the previous focused test. Keep the
//! test's listing locally by tree, family and Cargo package selection, and a gate's in memory
//! for its next pass. Reuse requires the same listing inputs and product declarations, the
//! same observed reads, and current builds for that selection. Each caller keys the checks
//! again and applies its own filters.

use super::super::{OpenTree, RunOptions};
use super::{
    Arc, BTreeMap, CheckRun, Checks, Family, HashMap, InputHash, ListError, Listed, Listing,
    ListingKey, Origin, PoisonError, Reads, hash, inputs, observed, read_checks,
};
use crate::server::Context;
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

impl Checks {
    /// [`Checks::list`] for `scope`, or what a focused test or earlier gate listed for it.
    #[allow(clippy::too_many_arguments)]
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
                Some((packages, hash))
            })
            .flatten();
        if let Some((packages, hash)) = &selection
            && let Some(listing) = self.scoped_again(ctx, tree, name, needs, hash, packages)
        {
            run.listings_kept += 1;
            return Ok(listing);
        }
        let listing = self.list(
            ctx,
            tree,
            name,
            family,
            options,
            run,
            Some(key),
            None,
            Some(scope),
        )?;
        // An edit during the listing must not be filed under the inputs from before it.
        if let Some((packages, hash)) = selection
            && !listing.partial
            && matches!(listing.origin, Origin::Scoped)
            && listing.checks.iter().all(|c| c.refused.is_none())
            && self.listing_hashes(ctx, tree, &[(name, family)]).get(name) == Some(&listing_hash)
            && let Some(reads) = &listing.reads
            && let Some(reads_hash) = Self::reads_hash(ctx, tree, reads)
        {
            let scoped = Scoped {
                packages,
                hash,
                reads_hash,
                checks: listing.checks.clone(),
                reads: reads.clone(),
            };
            if test {
                if let Ok(text) = serde_json::to_string(&scoped) {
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
        Ok(listing)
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
        if Self::reads_hash(ctx, tree, &last.reads)? != last.reads_hash {
            return None;
        }
        // The checks' commands expect the build the listing would have made.
        super::super::products::all_current(ctx, tree, needs, packages).then_some(Listing {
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
