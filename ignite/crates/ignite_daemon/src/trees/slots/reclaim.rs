//! Clearing an idle tree's build directories for a build slot or disk space.
//!
//! Each clear is recorded as a `clean` tree event. It used to be only a daemon log line, so a
//! tree's next build compiled every crate from nothing and the records showed no cause: in the
//! 20.5 hours from 2026-12-09 06:00Z, 61 builds compiled nine tenths or more of their units
//! from nothing with no seed or cleanup recorded since the same product's previous build in the
//! tree, 12 of the fleet's 49 core-hours of such compiles.

use std::collections::BTreeSet;
use std::fs::File;
use std::path::{Path, PathBuf};

use ignite_core::ids::TreeId;
use ignite_core::traits::Result;
use ignite_store::local::{rows, trees as store};

use super::super::{Kind, Locked, Trees, disk, reset, store_error};
use super::cleanup::CleanupLock;
use super::{invalidate_artifacts, try_exclusive, uses_ordinary_slot};
use crate::build::DiskRoom;

/// Cloned outputs can share most of their blocks. Bound how many free ticket trees a single
/// build preparation clears to restore volume headroom.
const MAX_IDLE_CLEARS: usize = 3;

pub(super) struct Reclaim {
    row: rows::Tree,
    guard: File,
    id: TreeId,
    directories: Vec<PathBuf>,
    unheld: bool,
}

impl Trees {
    /// A build can have a slot but too few free bytes. Only a free ticket tree on the
    /// requesting volume can help here. Leave even unheld leases and landing trees alone.
    pub(crate) fn reclaim_idle_for_room(
        &self,
        tree: &TreeId,
        volume: &Path,
        spare: &BTreeSet<String>,
    ) -> Result<Option<TreeId>> {
        let candidate = {
            let mut locked = self.lock();
            if locked.build_space.reclaiming.is_some() {
                return Ok(None);
            }
            let mut rows = store::all(&locked.db).map_err(|error| store_error(&error))?;
            rows.retain(|row| {
                row.id != tree.as_str()
                    && row.kind == Kind::Ticket.as_str()
                    && row.state == store::State::Free.as_str()
                    && self.occupied(&locked, row)
                    && ignite_os::clones::same_volume(volume, Path::new(&row.path))
            });
            self.reclaim_candidate(&mut locked, &mut rows, true, spare)?
        };
        let Some(candidate) = candidate else {
            return Ok(None);
        };
        let id = candidate.id.clone();
        let _step = crate::steps::during(format!("clearing idle outputs in {id} for disk space"));
        self.finish_reclaim(candidate, "disk space")?;
        Ok(Some(id))
    }

    /// Clears a free ticket tree's outputs or, once no free tree is left to clear, trims a leased
    /// one that no command uses. Returns the tree it cleaned, and never one named in `spare`.
    pub(crate) fn make_idle_room(
        &self,
        tree: &TreeId,
        volume: &Path,
        ceiling: u64,
        spare: &BTreeSet<String>,
    ) -> Result<Option<TreeId>> {
        match self.reclaim_idle_for_room(tree, volume, spare)? {
            Some(id) => Ok(Some(id)),
            None => self.trim_idle_lease(tree, volume, ceiling, spare),
        }
    }

    /// Cleans the outputs of one leased ticket tree toward `ceiling`, by file size, when they
    /// exceed it and nothing uses the tree. The lease stays with its holder.
    ///
    /// Trees seeded from each other share blocks that no tree's private bytes include, and a
    /// tree is otherwise cleaned only before its own next build. On December 30, 2026 two leased
    /// trees that were not building held 157 GB each, of which each counted under 27 GB as its
    /// own, and the other trees' builds filled the volume.
    fn trim_idle_lease(
        &self,
        tree: &TreeId,
        volume: &Path,
        ceiling: u64,
        spare: &BTreeSet<String>,
    ) -> Result<Option<TreeId>> {
        let mut leased = {
            let locked = self.lock();
            let mut rows = store::all(&locked.db).map_err(|error| store_error(&error))?;
            rows.retain(|row| {
                row.id != tree.as_str()
                    && !spare.contains(&row.id)
                    && row.kind == Kind::Ticket.as_str()
                    && row.state == store::State::Leased.as_str()
                    && self.occupied(&locked, row)
                    && !disk::id_of(row).is_ok_and(|id| locked.build_space.active.contains_key(&id))
                    && ignite_os::clones::same_volume(volume, Path::new(&row.path))
            });
            rows
        };
        leased.sort_by(|a, b| a.last_used.cmp(&b.last_used).then_with(|| a.id.cmp(&b.id)));
        for row in leased {
            let id = disk::id_of(&row)?;
            // Holding the lock first keeps a build from starting while the outputs are measured.
            let CleanupLock::Acquired(mut guard) = self.probe_cleanup_lock(&id, &row, "")? else {
                continue;
            };
            let dirs = self.directories(&self.lock(), &row);
            let measured = disk::Measurement::read(&dirs, None)?;
            if measured.logical <= ceiling {
                continue;
            }
            let released = self.clean_build_outputs(
                &id,
                &dirs,
                &measured.fingerprints,
                (
                    measured.logical,
                    ceiling,
                    disk::Size::Logical,
                    disk::CleanupMode::DiskPressure,
                ),
                &mut guard,
            )?;
            // The next build in the tree measures what is left.
            self.lock().build_space.sizes.remove(&id);
            if released > 0 {
                return Ok(Some(id));
            }
        }
        Ok(None)
    }

    /// Reclaims idle ticket trees when a multi-tree build exceeds its ceiling under disk pressure,
    /// returning updated headroom and size parameters.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn resolve_volume_headroom(
        &self,
        tree: &TreeId,
        ceiling: u64,
        (mut has_headroom, mut size, mut mode): (bool, disk::Size, disk::CleanupMode),
        (checkout_only, mut volume): (bool, Option<super::cleanup::VolumeRoom>),
        measured: &disk::Measurement,
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> (
        bool,
        disk::Size,
        disk::CleanupMode,
        Option<super::cleanup::VolumeRoom>,
        u64,
    ) {
        let mut bytes = measured.bytes(size);
        if bytes > ceiling
            && !has_headroom
            && !checkout_only
            && let Some(vol) = &mut volume
            && vol.free < ceiling
        {
            let (volume_root, _) = self.build_volume();
            if let Some(free) = self.reclaim_idle_for_headroom(
                tree,
                &volume_root,
                ceiling,
                vol.free,
                probe,
                stopped,
            ) {
                vol.free = free;
                if free >= ceiling {
                    has_headroom = true;
                    size = disk::Size::Private;
                    mode = disk::CleanupMode::Routine;
                    bytes = measured.bytes(size);
                }
            }
        }
        (has_headroom, size, mode, volume, bytes)
    }

    /// Cleans up to [`MAX_IDLE_CLEARS`] idle ticket trees on `volume` while available space is
    /// below `ceiling`, so an active build or tip round does not stall on disk-pressure cleanup
    /// while unrelated idle trees hold the volume's space.
    pub(super) fn reclaim_idle_for_headroom(
        &self,
        tree: &TreeId,
        volume: &Path,
        ceiling: u64,
        initial: u64,
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> Option<u64> {
        let mut cleared = BTreeSet::new();
        let mut available = Some(initial);
        while cleared.len() < MAX_IDLE_CLEARS
            && available.is_some_and(|free| free < ceiling)
            && !stopped()
        {
            match self.make_idle_room(tree, volume, ceiling, &cleared) {
                Ok(Some(id)) => {
                    cleared.insert(id.to_string());
                    available = probe.available(volume);
                }
                Ok(None) => break,
                Err(error) => {
                    eprintln!("ignite: could not clear idle outputs for {tree}: {error}");
                    break;
                }
            }
        }
        available
    }

    /// The free or unheld tree among the occupied `rows` that a build clears for its slot,
    /// locked for the deletion; only an ordinary tree when `ordinary_full`, and never one named
    /// in `spare`.
    pub(super) fn reclaim_candidate(
        &self,
        locked: &mut Locked,
        rows: &mut [rows::Tree],
        ordinary_full: bool,
        spare: &BTreeSet<String>,
    ) -> Result<Option<Reclaim>> {
        // Evict free ticket and idle trees before landing trees, which tip verification and
        // foreground landings reuse every round.
        rows.sort_by(|a, b| {
            uses_ordinary_slot(b)
                .cmp(&uses_ordinary_slot(a))
                .then_with(|| a.last_used.cmp(&b.last_used))
                .then_with(|| a.id.cmp(&b.id))
        });
        for row in rows.iter().filter(|row| {
            (!ordinary_full || uses_ordinary_slot(row))
                && !spare.contains(&row.id)
                && Self::reclaimable(locked, row)
        }) {
            if let Some(guard) = try_exclusive(Path::new(&row.path))?
                && self.tree_processes_clear(&disk::id_of(row)?, Path::new(&row.path))?
            {
                let id = disk::id_of(row)?;
                let unheld = reset::is_unheld_lease(row, &locked.vanished);
                let from = if unheld {
                    store::State::Leased
                } else {
                    store::State::Free
                };
                if !store::transition(
                    &locked.db,
                    &row.id,
                    from,
                    store::State::Resetting,
                    &self.now(),
                )
                .map_err(|error| store_error(&error))?
                {
                    return Ok(None);
                }
                locked.build_space.reclaiming = Some(id.clone());
                locked.build_space.sizes.remove(&id);
                return Ok(Some(Reclaim {
                    row: row.clone(),
                    guard,
                    id,
                    directories: self.directories(locked, row),
                    unheld,
                }));
            }
        }
        Ok(None)
    }

    pub(super) fn finish_reclaim(&self, candidate: Reclaim, reason: &str) -> Result<()> {
        let Reclaim {
            mut row,
            mut guard,
            id,
            directories,
            unheld,
        } = candidate;
        self.inner.builds.forget(&id);
        let cleared = invalidate_artifacts(&mut guard).and_then(|()| {
            directories
                .iter()
                .try_for_each(|dir| disk::remove_output(dir))
        });
        if unheld {
            store::State::Free.as_str().clone_into(&mut row.state);
            row.leased_at = None;
            row.branch = None;
            row.owner = None;
            eprintln!("ignite: reclaimed unheld leased tree {id} for a build slot");
        }
        row.built_commit = None;
        drop(guard);
        let restored = self.put_back(&row);
        self.lock().build_space.reclaiming = None;
        restored?;
        cleared?;
        // The bytes are not measured: walking a whole target directory before deleting it
        // would add minutes of disk reads to the build waiting for the slot.
        self.record_tree_event(
            &self.lock(),
            &id,
            "clean",
            Some(format!("build directories for {reason}")),
            None,
            None,
        );
        self.report_cleanup(format!("cleared {id}'s build directories for {reason}"));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trees::tests::Fixture;

    #[test]
    fn a_landing_takes_a_released_slot_while_another_tree_is_still_being_cleared() {
        let f = Fixture::with_landing(1, 3, 1);
        let idle = f.lease("T.1", false);
        let writer = f.trees.lease_landing("writer", &f.tip()).unwrap().unwrap();
        let land = f.trees.lease_landing("replay", &f.tip()).unwrap().unwrap();
        let second = f.trees.lease_landing("tip", &f.tip()).unwrap().unwrap();
        let output = idle.path.join("out");
        std::fs::create_dir_all(&output).unwrap();
        let mut locked = f.trees.lock();
        store::release(
            &locked.db,
            idle.tree.as_str(),
            Some(f.tip().as_str()),
            &f.trees.now(),
        )
        .unwrap();
        let row = store::get(&locked.db, idle.tree.as_str()).unwrap().unwrap();
        let cleanup = f
            .trees
            .reclaim_candidate(&mut locked, &mut [row], false, &BTreeSet::new())
            .unwrap()
            .unwrap();
        drop(locked);

        let active = f
            .trees
            .take_slot(&writer.tree, &[], false, 2)
            .unwrap()
            .unwrap();
        std::fs::remove_dir(&output).unwrap();
        assert!(
            f.trees
                .take_slot(&land.tree, &[], true, 2)
                .unwrap()
                .is_none(),
            "the active writer and unfinished deletion each still account for a slot"
        );
        drop(active);
        let replay = f
            .trees
            .take_slot(&land.tree, &[], true, 2)
            .unwrap()
            .expect("the writer freed a slot that the replay may use during cleanup");
        assert!(
            f.trees
                .take_slot(&second.tree, &[], true, 2)
                .unwrap()
                .is_none()
        );

        f.trees.finish_reclaim(cleanup, "a build slot").unwrap();
        assert!(
            f.trees
                .take_slot(&second.tree, &[], true, 2)
                .unwrap()
                .is_some()
        );
        drop(replay);
    }
}
