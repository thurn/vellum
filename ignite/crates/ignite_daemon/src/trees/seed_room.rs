//! Unpacking a build pack into a checkout whose disk may be nearly full of its own build.
//!
//! `ignite start` runs again in a container that has worked for hours, for example to update its
//! `ignite`. By then a newer pack is on the mirror, and the checkout holds the pack it started
//! from, everything built since and the incremental caches. The new pack is unpacked beside all of
//! that before it replaces it. Room for builds is kept at about 10 GB, and a pack needs more, so
//! on December 23, 2026 it did not fit in two such containers. So when a pack does not fit, the
//! unpack first trims what no build needs. When it still does not fit, the checkout keeps the
//! outputs it has ([`Trees::has_build_outputs`]) and builds what is missing.

use std::path::{Path, PathBuf};

use ignite_core::ids::{Commit, TreeId};
use serde::{Deserialize, Serialize};

use super::super::Trees;
use super::super::disk::{Known, profile_dirs};
use super::super::seed::Seeding;
use super::super::store_error;
use super::fit::is_required;
use super::{
    Blocker, Outcome, Pack, PackLock, cargo_home, free_bytes, home, lock_for_pack, outermost,
    recorded, rustc_version, wanted_outside,
};
use ignite_store::local::trees as store;

/// How often an unpack makes room and tries again. The first shortage can be of room for the
/// download alone, and only the manifest that it brings says how much the whole pack needs.
pub(super) const CLEANINGS: usize = 2;

/// Inputs to the lease's successful pack restore. Keep the receipt in the Git directory so a
/// fresh checkout at the same path cannot inherit it.
#[derive(Deserialize, PartialEq, Serialize)]
struct RestoreInputs {
    head: Commit,
    fallback: Option<Commit>,
    url: String,
    required: Vec<String>,
    #[serde(default)]
    reserve: u64,
    /// The `outside` folders the ticket's checks use, which change what a restore keeps.
    #[serde(default)]
    wanted: Vec<String>,
    dirs: Vec<String>,
    rustc: String,
    cargo_home: PathBuf,
    home: PathBuf,
}

#[derive(Deserialize, Serialize)]
struct RestoreReceipt {
    inputs: RestoreInputs,
    pack: Commit,
    restored: Vec<String>,
}

/// The outcome of a restore that would repeat the one recorded at `receipt_path`: the same
/// `inputs`, the pack still recorded beside `checkout`, and every restored directory still filled.
fn already_restored(
    checkout: &Path,
    receipt_path: &Path,
    inputs: &RestoreInputs,
) -> Option<Outcome> {
    let bytes = std::fs::read(receipt_path).ok()?;
    let receipt = serde_json::from_slice::<RestoreReceipt>(&bytes).ok()?;
    let filled = |dir: &String| {
        std::fs::read_dir(checkout.join(dir))
            .is_ok_and(|mut entries| matches!(entries.next(), Some(Ok(_))))
    };
    (receipt.inputs == *inputs
        && recorded(checkout).as_ref() == Some(&receipt.pack)
        && !receipt.restored.is_empty()
        && receipt.restored.iter().all(filled))
    .then(|| {
        Outcome::Skipped(format!(
            "the checkout's build, at {}, already restored the cloud build pack",
            receipt.pack
        ))
    })
}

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
        reserve: u64,
        fallback: Option<&Commit>,
    ) -> Result<Outcome, String> {
        self.unpack_cloud_pack_with(tree, url, required, reserve, fallback, &free_bytes)
    }

    /// [`Trees::unpack_cloud_pack`], measuring free space with `free` ([`Pack::free`]).
    pub(super) fn unpack_cloud_pack_with(
        &self,
        tree: &TreeId,
        url: &str,
        required: &[String],
        reserve: u64,
        fallback: Option<&Commit>,
        free: &dyn Fn(&Path) -> Option<u64>,
    ) -> Result<Outcome, String> {
        let checkout = self
            .path(tree)
            .ok_or_else(|| format!("tree {tree} has no path"))?;
        let git_dir = ignite_git::tracked::git_dir(&checkout).map_err(|error| error.to_string())?;
        let receipt_path = git_dir.join("ignite-cloud-pack-restore.json");
        let inputs = RestoreInputs {
            head: ignite_git::refs::head(&checkout).map_err(|error| error.to_string())?,
            fallback: fallback.cloned(),
            url: url.trim_end_matches('/').to_owned(),
            required: required.to_vec(),
            reserve,
            wanted: wanted_outside(&checkout),
            dirs: self.inner.config.keep.get().to_vec(),
            rustc: rustc_version(&checkout)?,
            cargo_home: cargo_home()?,
            home: home()?,
        };
        // The restore this lease already made needs no wait for the commands that use it.
        let restored = |_: &Blocker| Ok(already_restored(&checkout, &receipt_path, &inputs));
        let _command = match lock_for_pack(self, &checkout, tree, restored)? {
            PackLock::Held(lock, _) => lock,
            PackLock::InUse(command) => return Ok(Outcome::InUse(command)),
            PackLock::Unneeded { outcome, .. } => return Ok(outcome),
        };
        let _seeding = Seeding::start(checkout.clone(), tree.clone());
        let _step = crate::steps::during("unpacking the cloud build pack");
        let built = self
            .row(tree)
            .ok()
            .and_then(|row| row.built_commit)
            .and_then(|commit| Commit::new(&commit).ok());
        let recorded_pack = recorded(&checkout);
        if let Some(outcome) = already_restored(&checkout, &receipt_path, &inputs) {
            return Ok(outcome);
        }
        // Invalidate before trying a replacement. A missing or incomplete receipt always
        // falls back to normal pack selection and disk admission.
        if let Err(error) = std::fs::remove_file(&receipt_path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            return Err(format!("invalidating {}: {error}", receipt_path.display()));
        }
        let pack = Pack {
            url: &inputs.url,
            checkout: &checkout,
            dirs: &inputs.dirs,
            rustc: &inputs.rustc,
            cargo_home: &inputs.cargo_home,
            home: &inputs.home,
            // The old pack's commit alone cannot prove its outputs match changed inputs.
            built: built
                .as_ref()
                .filter(|commit| Some(*commit) != recorded_pack.as_ref()),
            required,
            reserve,
            free,
            fallback,
        };
        let mut outcome = super::unpack(&pack)?;
        for _ in 0..CLEANINGS {
            let Outcome::NoRoom(short) = &outcome else {
                break;
            };
            // A ticket with its own startup floor checks and reclaims space before
            // building. Keep its existing debug inputs, including incremental caches,
            // when the optional archive cannot fit beside them.
            if reserve > 0 || self.trim_for_pack(tree, short.missing)? == 0 {
                break;
            }
            outcome = super::unpack(&pack)?;
        }
        if matches!(outcome, Outcome::Unpacked { .. }) {
            self.inner.builds.forget(tree);
        }
        self.took(tree, &checkout, &outcome)?;
        if let Outcome::Unpacked { commit, dirs, .. } = &outcome {
            let receipt = RestoreReceipt {
                inputs,
                pack: commit.clone(),
                restored: dirs.clone(),
            };
            if let Ok(bytes) = serde_json::to_vec(&receipt) {
                let pending = receipt_path.with_extension("tmp");
                if std::fs::write(&pending, bytes).is_ok() {
                    let _ = std::fs::rename(&pending, &receipt_path);
                }
            }
        }
        Ok(outcome)
    }

    /// Trims `missing` bytes of outputs that no build needs, and returns the bytes freed. The
    /// caller holds the tree's exclusive command lock.
    pub(super) fn trim_for_pack(&self, tree: &TreeId, missing: u64) -> Result<u64, String> {
        let dirs = {
            let locked = self.lock();
            let row = store::get(&locked.db, tree.as_str())
                .map_err(|error| store_error(&error).to_string())?
                .ok_or_else(|| format!("tree {tree} has no row"))?;
            self.directories(&locked, &row)
        };
        self.reclaim_locked(
            tree,
            &dirs,
            missing,
            "the cloud build pack",
            &mut Known::default(),
        )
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
