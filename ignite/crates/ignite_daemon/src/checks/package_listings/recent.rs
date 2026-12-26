//! What named tests listed of single packages, for the next name asked for in the same tree.
//!
//! A second `ignite test` often names a subset of the first one's packages, or one more. The
//! first one's listing was not kept, so the second one built and listed all of them again.
//! An entry serves only while its package's hash is what it was (see the parent module), so a
//! changed manifest or a new name lists the package again. A dependency's edit changes no
//! names, so the listing is reused; the run's build still recompiles what depends on it.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use ignite_core::ids::{InputHash, TreeId};
use ignite_core::manifest::Family;

use super::super::listings::{Kept, Listing};
use super::super::observed::Reads;
use super::super::{Checks, Listed, OpenTree};
use crate::server::Context;

/// The entries of each tree and family, by package: a newer listing replaces a package's.
pub(crate) type RecentPackages = Mutex<HashMap<(TreeId, String), BTreeMap<String, Recent>>>;

/// One package's part of a listing made for a name.
#[derive(Clone)]
pub(crate) struct Recent {
    hash: Option<InputHash>,
    checks: Vec<Arc<Listed>>,
    reads: Option<Reads>,
}

impl Recent {
    /// The entry of `package` in `listing`, not yet hashed.
    fn of(package: &str, listing: &Listing) -> Self {
        let checks = listing
            .checks
            .iter()
            .filter(|c| c.package.as_deref() == Some(package))
            .cloned()
            .collect();
        let reads = listing.reads.clone().map(|mut reads| {
            reads.retain(|p, _| p == package);
            reads
        });
        Self {
            hash: None,
            checks,
            reads,
        }
    }

    /// Puts this entry in place of what `listing` says of `package`.
    fn replace_in(&self, package: &str, listing: &mut Kept) {
        listing
            .checks
            .retain(|c| c.package.as_deref() != Some(package));
        listing.checks.extend(self.checks.iter().cloned());
        if let Some(reads) = &mut listing.reads {
            reads.retain(|p, _| p != package);
        }
        if let Some(own) = self.reads.clone() {
            listing.reads.get_or_insert_default().extend(own);
        }
    }
}

impl Checks {
    /// The hash of each package of the newest listing of `name`, with `entries` in place of
    /// what it says of their packages, so that their observed reads are hashed.
    pub(super) fn recent_hashes(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        entries: &BTreeMap<String, Recent>,
    ) -> Option<BTreeMap<String, InputHash>> {
        let mut listing = self.latest_listing(name)?;
        for (package, entry) in entries {
            entry.replace_in(package, &mut listing);
        }
        self.package_hashes(ctx, tree, family, &listing)
    }

    /// Moves each package of `changed` that an entry still answers for into `base`.
    pub(super) fn take_recent(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        base: &mut Kept,
        changed: &mut Vec<String>,
    ) {
        let entries: BTreeMap<String, Recent> = {
            let recent = self.recent_packages.lock();
            let recent = recent.unwrap_or_else(PoisonError::into_inner);
            let Some(held) = recent.get(&(tree.id.clone(), name.to_owned())) else {
                return;
            };
            changed
                .iter()
                .filter_map(|p| Some((p.clone(), held.get(p)?.clone())))
                .collect()
        };
        if entries.is_empty() {
            return;
        }
        let Some(now) = self.recent_hashes(ctx, tree, (name, family), &entries) else {
            return;
        };
        for (package, entry) in &entries {
            if entry.hash.is_some() && entry.hash.as_ref() == now.get(package) {
                entry.replace_in(package, base);
                changed.retain(|p| p != package);
            }
        }
    }

    /// Remembers what `fresh` lists of the `listed` packages, leaving out each one whose hash
    /// is no longer what it was `before` the listing.
    pub(super) fn remember_recent(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        listed: &[String],
        fresh: &Listing,
        before: &BTreeMap<String, InputHash>,
    ) {
        let after = self.recent_hashes(ctx, tree, (name, family), &BTreeMap::new());
        let mut entries: BTreeMap<String, Recent> = listed
            .iter()
            .filter(|p| before.get(*p) == after.as_ref().and_then(|a| a.get(*p)))
            .map(|p| (p.clone(), Recent::of(p, fresh)))
            .collect();
        let Some(hashes) = self.recent_hashes(ctx, tree, (name, family), &entries) else {
            return;
        };
        for (package, entry) in &mut entries {
            entry.hash = hashes.get(package).cloned();
        }
        let recent = self.recent_packages.lock();
        recent
            .unwrap_or_else(PoisonError::into_inner)
            .entry((tree.id.clone(), name.to_owned()))
            .or_default()
            .extend(entries);
    }
}
