//! Fewer build slots on a volume that the trees share with other files.
//!
//! A tree space set in GB is what the operator expected the volume to spare. Files outside the
//! trees keep growing after it is set. On December 26, 2026 `cygnus` had 700 GB configured on a
//! 1,000 GB volume where other files had grown to 435 GB, so its eight 87 GB slots let the trees
//! fill the disk and running builds failed with `No space left on device`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use ignite_core::fleet::{TreeSettings, TreeSpace};
use ignite_core::traits::Result;
use ignite_os::clones::same_volume;
use ignite_os::system::DiskSpace;
use ignite_store::local::trees as store;

use super::super::{Locked, Trees, disk, store_error};
use super::{ceiling_bytes, slot_count, volume_space};

/// What the volume holding the trees had for them when their outputs were last measured.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct VolumeUse {
    /// The trees' root at the time. A measurement of another root says nothing about this one.
    pub root: PathBuf,
    pub total: u64,
    /// The bytes used by everything except the trees' build outputs.
    pub outside: u64,
}

impl VolumeUse {
    /// The most that the trees' outputs can hold together before the volume is full.
    pub(crate) fn room(&self) -> u64 {
        self.total.saturating_sub(self.outside)
    }

    fn new(root: PathBuf, disk: DiskSpace, trees: &[disk::Measurement]) -> Self {
        // Trees seeded from each other share blocks, which no tree's private bytes include.
        // Counting them once, by the tree that shares the most, keeps them out of `outside`.
        let private: u64 = trees.iter().map(|tree| tree.private).sum();
        let shared = trees
            .iter()
            .map(|tree| tree.logical.saturating_sub(tree.private))
            .max()
            .unwrap_or_default();
        let used = disk.total.saturating_sub(disk.available);
        Self {
            root,
            total: disk.total,
            outside: used.saturating_sub(private.saturating_add(shared)),
        }
    }
}

/// The slots that fit in `volume`, when the tree space is a number of GB. `auto` is only for a
/// volume that holds nothing but trees, whose size already is the limit.
fn slots_that_fit(settings: &TreeSettings, volume: &VolumeUse) -> Option<u32> {
    if !matches!(settings.tree_space_gb, Some(TreeSpace::Gigabytes(_))) {
        return None;
    }
    let slots = (volume.room() / ceiling_bytes(settings)).max(1);
    Some(u32::try_from(slots).unwrap_or(u32::MAX))
}

impl Trees {
    /// The machine's build slots: those its settings give, or fewer when the files outside the
    /// trees leave the volume no room for them all.
    pub(super) fn configured_slots(&self, locked: &Locked) -> u32 {
        let root = self.root_in(&locked.db);
        let settings =
            crate::fleet_notice::read(&locked.db).map_or_else(TreeSettings::default, |n| n.trees);
        let disk = match settings.tree_space_gb {
            Some(TreeSpace::Gigabytes(_)) => None,
            _ => volume_space(&root),
        };
        let configured = slot_count(&settings, disk);
        locked
            .build_space
            .volume_use
            .as_ref()
            .filter(|volume| volume.root == root)
            .and_then(|volume| slots_that_fit(&settings, volume))
            .map_or(configured, |fit| configured.min(fit))
    }

    /// The last measurement of the volume under the current tree root.
    pub(crate) fn volume_use(&self) -> Option<VolumeUse> {
        let locked = self.lock();
        let root = self.root_in(&locked.db);
        let volume = locked.build_space.volume_use.clone();
        volume.filter(|volume| volume.root == root)
    }

    #[cfg(test)]
    pub(in crate::trees) fn set_volume_use(&self, volume: VolumeUse) {
        self.lock().build_space.volume_use = Some(volume);
    }

    /// Measures every tree's outputs, records what the rest of the volume holds, and returns the
    /// bytes of the largest tree. `None` when the outputs cannot be read.
    pub(in crate::trees) fn measure_volume(&self) -> Option<u64> {
        let (root, _) = self.build_volume();
        let before = volume_space(&root);
        let mut largest = 0;
        let mut here = Vec::new();
        for dirs in self.build_directories().ok()? {
            let measured = disk::Measurement::read(&dirs, None).ok()?;
            largest = largest.max(measured.private);
            // A tree under an earlier root can be on another volume.
            if dirs.iter().any(|dir| same_volume(&root, dir)) {
                here.push(measured);
            }
        }
        // The walk takes minutes. Of the two readings, the one with more free space leaves out
        // both what builds wrote and what cleanups deleted meanwhile, neither of which is a
        // file outside the trees.
        let disk = before
            .into_iter()
            .chain(volume_space(&root))
            .max_by_key(|disk| disk.available);
        if let Some(disk) = disk {
            self.lock().build_space.volume_use = Some(VolumeUse::new(root, disk, &here));
        }
        Some(largest)
    }

    /// Clears free trees, the least recently used first, while more trees hold outputs than fit
    /// on the volume. A build in a tree that already holds outputs needs no new slot, so without
    /// this the trees admitted before the volume filled up would all keep growing.
    pub(in crate::trees) fn clear_trees_that_do_not_fit(&self) -> Result<()> {
        loop {
            let candidate = {
                let mut locked = self.lock();
                let settings = crate::fleet_notice::read(&locked.db)
                    .map_or_else(TreeSettings::default, |n| n.trees);
                let total = self.configured_slots(&locked);
                let overcommitted = matches!(settings.tree_space_gb, Some(TreeSpace::Gigabytes(_)))
                    && total < slot_count(&settings, None);
                if !overcommitted || locked.build_space.reclaiming.is_some() {
                    return Ok(());
                }
                let mut rows = store::all(&locked.db).map_err(|error| store_error(&error))?;
                rows.retain(|row| self.occupied(&locked, row));
                let extra = self.verification_slot(&locked, rows.iter());
                if rows.len() <= (total + extra) as usize {
                    return Ok(());
                }
                self.reclaim_candidate(&mut locked, &mut rows, false, &BTreeSet::new())?
            };
            let Some(candidate) = candidate else {
                return Ok(());
            };
            self.finish_reclaim(candidate, "disk space")?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_that_trees_share_are_not_counted_as_other_files() {
        let tree = |private, logical| disk::Measurement {
            private,
            logical,
            fingerprints: BTreeSet::new(),
        };
        let disk = DiskSpace {
            total: 1_000,
            available: 400,
        };
        // 50 bytes shared by both trees, 150 of their own, and 400 of other files.
        let volume = VolumeUse::new("/trees".into(), disk, &[tree(100, 150), tree(50, 100)]);
        assert_eq!((volume.outside, volume.room()), (400, 600));
    }
}
