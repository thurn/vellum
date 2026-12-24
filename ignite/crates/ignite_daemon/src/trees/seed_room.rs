//! Unpacking a build pack into a checkout whose disk may be nearly full of its own build.
//!
//! `ignite start` runs again in a container that has worked for hours, for example to update its
//! `ignite`. By then a newer pack is on the mirror, and the checkout holds the pack it started
//! from, everything built since and the incremental caches. The new pack is unpacked beside all of
//! that before it replaces it. Room for builds is kept at about 10 GB, and a pack needs more, so
//! on December 23, 2026 it did not fit in two such containers. So when a pack does not fit, the
//! unpack first trims what no build needs. When it still does not fit, the checkout keeps the
//! outputs it has ([`Trees::has_build_outputs`]) and builds what is missing.

use std::path::Path;

use ignite_core::ids::{Commit, TreeId};

use super::super::Trees;
use super::super::disk::profile_dirs;
use super::super::seed::Seeding;
use super::super::store_error;
use super::fit::is_required;
use super::{
    Outcome, Pack, PackLock, cargo_home, free_bytes, home, lock_for_pack, outermost, rustc_version,
};
use ignite_store::local::trees as store;

/// How often an unpack makes room and tries again. The first shortage can be of room for the
/// download alone, and only the manifest that it brings says how much the whole pack needs.
const CLEANINGS: usize = 2;

impl Trees {
    /// Replaces `tree`'s Cargo target directories with the mirror's pack nearest its checked-out
    /// commit, while every build in the tree waits ([`super::super::wait_until_seeded`]), and
    /// records the pack's commit as the tree's build. `required` are `[pool.cloud] repack_paths`
    /// ([`Pack::required`]). When the pack does not fit, trims the tree's replaced builds and
    /// incremental caches and tries again. `Err` says why nothing was unpacked, and the tree then
    /// builds as it would have.
    pub fn unpack_cloud_pack(
        &self,
        tree: &TreeId,
        url: &str,
        required: &[String],
        fallback: Option<&Commit>,
    ) -> Result<Outcome, String> {
        self.unpack_cloud_pack_with(tree, url, required, fallback, &free_bytes)
    }

    /// [`Trees::unpack_cloud_pack`], measuring free space with `free` ([`Pack::free`]).
    pub(super) fn unpack_cloud_pack_with(
        &self,
        tree: &TreeId,
        url: &str,
        required: &[String],
        fallback: Option<&Commit>,
        free: &dyn Fn(&Path) -> Option<u64>,
    ) -> Result<Outcome, String> {
        let checkout = self
            .path(tree)
            .ok_or_else(|| format!("tree {tree} has no path"))?;
        let _command = match lock_for_pack(self, &checkout, tree)? {
            PackLock::Held(lock) => lock,
            PackLock::InUse(command) => return Ok(Outcome::InUse(command)),
        };
        let _seeding = Seeding::start(checkout.clone(), tree.clone());
        let _step = crate::steps::during("unpacking the cloud build pack");
        let built = self
            .row(tree)
            .ok()
            .and_then(|row| row.built_commit)
            .and_then(|commit| Commit::new(&commit).ok());
        let rustc = rustc_version(&checkout)?;
        let pack = Pack {
            url: url.trim_end_matches('/'),
            checkout: &checkout,
            dirs: &self.inner.config.keep.get(),
            rustc: &rustc,
            cargo_home: &cargo_home()?,
            home: &home()?,
            built: built.as_ref(),
            required,
            free,
            fallback,
        };
        let mut outcome = super::unpack(&pack)?;
        for _ in 0..CLEANINGS {
            let Outcome::NoRoom(short) = &outcome else {
                break;
            };
            if self.trim_for_pack(tree, short.missing)? == 0 {
                break;
            }
            outcome = super::unpack(&pack)?;
        }
        if matches!(outcome, Outcome::Unpacked { .. }) {
            self.inner.builds.forget(tree);
        }
        self.took(tree, &checkout, &outcome)?;
        Ok(outcome)
    }

    /// Trims `missing` bytes of outputs that no build needs, and returns the bytes freed. The
    /// caller holds the tree's exclusive command lock.
    fn trim_for_pack(&self, tree: &TreeId, missing: u64) -> Result<u64, String> {
        let dirs = {
            let locked = self.lock();
            let row = store::get(&locked.db, tree.as_str())
                .map_err(|error| store_error(&error).to_string())?
                .ok_or_else(|| format!("tree {tree} has no row"))?;
            self.directories(&locked, &row)
        };
        self.reclaim_locked(tree, &dirs, missing, "the cloud build pack")
            .map_err(|error| error.to_string())
    }

    /// Whether `tree` holds Cargo's outputs for a workspace that `required` (`[pool.cloud]
    /// repack_paths`) names. A landing there builds only what is missing, without a pack.
    pub fn has_build_outputs(&self, tree: &TreeId, required: &[String]) -> bool {
        let Some(checkout) = self.path(tree) else {
            return false;
        };
        outermost(&self.inner.config.keep.get())
            .iter()
            .filter(|dir| is_required(dir, required))
            .any(|dir| !profile_dirs(&checkout.join(dir)).is_empty())
    }
}

#[cfg(test)]
#[path = "seed_room_tests.rs"]
mod tests;
