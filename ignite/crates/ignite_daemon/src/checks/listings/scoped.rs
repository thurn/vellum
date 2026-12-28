//! The last listing of the packages a landing's gate chose, for the landing's next pass.
//!
//! Such a listing names none of the family's other tests, so it is not kept as the family's. A
//! landing whose tip moved therefore listed the same packages again on every pass, even when the
//! landed commits touched nothing the family's `list` can read.
//!
//! The daemon now remembers the listing for the tree. A pass uses it only while the packages, the
//! family's listing hash (its commands, toolchain and every declared input) and the contents of
//! every file its builds were observed to read are the same, and only while the tree still holds
//! the listed packages' build. A pass that has anything to build lists as before. The checks are
//! keyed again at the new tip either way, so each needs a verdict for the tip's inputs.

use super::super::{OpenTree, RunOptions};
use super::{
    BTreeMap, CheckRun, Checks, Family, HashMap, InputHash, ListError, Listing, ListingKey, Origin,
    PoisonError, inputs, observed,
};
use crate::server::Context;
use ignite_core::ids::TreeId;
use ignite_core::protocol::hub::RunStage;
use std::sync::Mutex;

/// The newest such listing of each family in each tree.
pub(in crate::checks) type ScopedListings = Mutex<HashMap<(TreeId, String), Scoped>>;

/// A listing of some packages and what it was made from.
pub(in crate::checks) struct Scoped {
    packages: Vec<String>,
    hash: InputHash,
    reads: InputHash,
    listing: Listing,
}

impl Checks {
    /// [`Checks::list`] for `scope`, or what an earlier gate in the tree listed for it from the
    /// same inputs.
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
        let remembers = options.stage == RunStage::Gate
            && !options.rerun
            && Self::lists_packages(family)
            && !family.machine_relative
            && !family.stage_history
            && family.digest_inputs.is_empty();
        if remembers && let Some(listing) = self.scoped_again(ctx, tree, name, family, &hash, scope)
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
            && let Some(reads) = Self::reads_hash(ctx, tree, &listing)
        {
            self.scoped_listings
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(
                    (tree.id.clone(), name.to_owned()),
                    Scoped {
                        packages: scope.to_vec(),
                        hash,
                        reads,
                        listing: listing.clone(),
                    },
                );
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
        let (listing, reads) = {
            let held = self.scoped_listings.lock();
            let held = held.unwrap_or_else(PoisonError::into_inner);
            let last = held.get(&(tree.id.clone(), name.to_owned()))?;
            if last.packages != scope || last.hash != *hash {
                return None;
            }
            (last.listing.clone(), last.reads.clone())
        };
        if Self::reads_hash(ctx, tree, &listing)? != reads {
            return None;
        }
        // The checks' commands expect the build the listing would have made.
        let packages = Self::selected(ctx, tree, family, scope);
        let needs = family.list_needs.as_ref().unwrap_or(&family.needs);
        (!packages.is_empty() && super::super::products::all_current(ctx, tree, needs, &packages))
            .then_some(listing)
    }

    /// The hash of every tracked file the listing's builds were observed to read. `None` when
    /// they could not be observed, so that the listing is not used again.
    fn reads_hash(ctx: &Context, tree: &OpenTree, listing: &Listing) -> Option<InputHash> {
        let reads: BTreeMap<_, _> = observed::tracked_only(listing.reads.as_ref()?, &tree.tracked);
        let paths = observed::every_path(&reads);
        let ids = inputs::object_ids(ctx.git.as_ref(), &tree.path, &paths).ok()?;
        Some(Self::sources_hash(&ids))
    }
}
