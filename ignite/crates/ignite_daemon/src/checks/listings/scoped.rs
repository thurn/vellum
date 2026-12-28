//! Reusing a focused test's or a previous gate's listing in a landing gate.
//!
//! Such a listing names none of the family's other tests, so it is not kept as the family's. A
//! landing whose tip moved therefore listed the same packages again on every pass, even when the
//! landed commits touched nothing the family's `list` can read.
//!
//! A cloud gate runs in a separate process from the focused test. Keep the test's listing
//! locally under a tree-specific name that cannot be a family, and a gate's in memory for
//! the next pass. A gate uses either listing only while the packages, the
//! family's listing hash (its commands, toolchain and every declared input) and the contents of
//! every file its builds were observed to read are the same, and only while the tree still holds
//! the listed packages' build. A pass that has anything to build lists as before. The checks are
//! keyed again at the new tip either way, so each needs a verdict for the tip's inputs.

use super::super::{OpenTree, RunOptions};
use super::{
    Arc, BTreeMap, CheckRun, Checks, Family, HashMap, InputHash, ListError, Listed, Listing,
    ListingKey, Origin, PoisonError, Reads, inputs, observed, read_checks,
};
use crate::server::Context;
use ignite_core::ids::TreeId;
use ignite_core::protocol::hub::RunStage;
use serde::{Deserialize, Serialize};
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

/// The local listing store also returns the newest listing by family. Never let a
/// listing of a few packages replace that inventory, even in the same tree.
fn focused(tree: &TreeId, name: &str) -> String {
    format!(":focused:{tree}:{name}")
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
        let hash = key.hash.clone();
        let test = options.stage == RunStage::Agent && options.verb == "test";
        let remembers = (test || options.stage == RunStage::Gate)
            && !options.rerun
            && Self::lists_packages(family)
            && !family.machine_relative
            && !family.stage_history
            && family.digest_inputs.is_empty();
        if remembers
            && !test
            && let Some(listing) = self.scoped_again(ctx, tree, name, family, &hash, scope)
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
        if remembers
            && !listing.partial
            && matches!(listing.origin, Origin::Scoped)
            && listing.checks.iter().all(|c| c.refused.is_none())
            && self.listing_hashes(ctx, tree, &[(name, family)]).get(name) == Some(&hash)
            && let Some(reads) = &listing.reads
            && let Some(reads_hash) = Self::reads_hash(ctx, tree, reads)
        {
            let scoped = Scoped {
                packages: scope.to_vec(),
                hash,
                reads_hash,
                checks: listing.checks.clone(),
                reads: reads.clone(),
            };
            if test {
                if let Ok(text) = serde_json::to_string(&scoped) {
                    self.cache
                        .store_unkept_listing(&focused(&tree.id, name), &text);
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

    fn scoped_again(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        hash: &InputHash,
        scope: &[String],
    ) -> Option<Listing> {
        let matches = |last: &Scoped| last.packages == scope && last.hash == *hash;
        let previous = {
            let held = self.scoped_listings.lock();
            let held = held.unwrap_or_else(PoisonError::into_inner);
            held.get(&(tree.id.clone(), name.to_owned()))
                .filter(|last| matches(last))
                .cloned()
        };
        let last = previous.or_else(|| {
            let text = self.cache.latest_listing(&focused(&tree.id, name))?;
            serde_json::from_str(&text).ok().filter(matches)
        })?;
        if Self::reads_hash(ctx, tree, &last.reads)? != last.reads_hash {
            return None;
        }
        // The checks' commands expect the build the listing would have made.
        let packages = Self::selected(ctx, tree, family, scope);
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        (!packages.is_empty() && super::super::products::all_current(ctx, tree, needs, &packages))
            .then_some(Listing {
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
