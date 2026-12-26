//! Count trees with compiled outputs and reserve a slot before a build or seed can write them.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::fleet::{FleetNotice, TreeSettings, TreeSpace};
use ignite_core::ids::{TicketId, TreeId};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};
use ignite_os::Native;
use ignite_os::occupants::{Occupant, Occupants as _};
use ignite_os::system::{DiskSpace, disk_space};
use ignite_store::local::{rows, trees as store};

use super::{Inner, Kind, Locked, Seeding, Trees, disk, store_error};
use crate::supervise::Run;

mod cleanup;
mod commands;
mod evict;
mod freeze;
mod occupancy;
mod reclaim;
mod sizing;

pub(super) use cleanup::CLOUD_HEADROOM_BYTES;
pub(super) use cleanup::CleanupLock;
pub(crate) use occupancy::caller_processes;
pub(super) use occupancy::describe_occupant;

pub(crate) use commands::{CommandOwner, SharedCommandLock};
pub(crate) use freeze::{FreezeNotice, hub_freeze_notice};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct BuildSlots {
    pub total: u32,
    pub free: u32,
}

impl std::fmt::Display for BuildSlots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} build slots, {} free", self.total, self.free)
    }
}

#[derive(Default)]
pub(super) struct BuildSpace {
    /// Output directories declared in a tree's own manifest can differ from the daemon's.
    outputs: BTreeMap<TreeId, BTreeSet<String>>,
    active: BTreeMap<TreeId, usize>,
    /// The last measurement of each tree's outputs. A finished build replaces it and a cleanup
    /// removes it.
    sizes: BTreeMap<TreeId, Arc<sizing::Sizing>>,
    reclaiming: bool,
    /// When a build first put off cleaning an over-ceiling tree because the tree was busy.
    deferred: BTreeMap<TreeId, Timestamp>,
    /// The free space after a trim that left nothing more to delete in a single-tree checkout,
    /// raised by any space freed since (`Trees::reclaim_for_room`).
    pub(super) trimmed_at: BTreeMap<TreeId, u64>,
    last_cleanup: Option<(Timestamp, String)>,
    legacy_commands: Vec<(PathBuf, Run)>,
    commands: commands::CommandOwners,
    freeze_notice: Option<FreezeNotice>,
}

#[derive(Clone)]
pub(crate) struct TreeBuildControl(Weak<Inner>);

impl TreeBuildControl {
    pub(crate) fn trees(&self) -> Option<Trees> {
        self.0.upgrade().map(|inner| Trees { inner })
    }
}

/// An empty tree counts as occupied while a build or seed may create its build directories.
/// Once the last writer leaves, the directories on disk are the record of its slot.
pub(crate) struct BuildSlot {
    trees: Trees,
    tree: TreeId,
}

impl Drop for BuildSlot {
    fn drop(&mut self) {
        let mut locked = self.trees.lock();
        if let Some(count) = locked.build_space.active.get_mut(&self.tree) {
            *count -= 1;
            if *count == 0 {
                locked.build_space.active.remove(&self.tree);
            }
        }
    }
}

pub(crate) fn volume_space(root: &Path) -> Option<DiskSpace> {
    let path = root.ancestors().find(|path| path.is_dir())?;
    disk_space(path).ok()
}

pub(crate) fn ceiling_bytes(settings: &TreeSettings) -> u64 {
    u64::from(settings.tree_ceiling_gb.max(1)) * BYTES_PER_GB
}

pub(crate) fn slot_count(settings: &TreeSettings, disk: Option<DiskSpace>) -> u32 {
    let space = match settings.tree_space_gb {
        Some(TreeSpace::Gigabytes(gb)) => u64::from(gb) * BYTES_PER_GB,
        Some(TreeSpace::Automatic(_)) | None => disk.map_or(0, |disk| disk.total),
    };
    u32::try_from((space / ceiling_bytes(settings)).max(1)).unwrap_or(u32::MAX)
}

fn configured_slots(root: &Path, settings: &TreeSettings) -> u32 {
    let disk = match settings.tree_space_gb {
        Some(TreeSpace::Gigabytes(_)) => None,
        _ => volume_space(root),
    };
    slot_count(settings, disk)
}

/// The slots ticket and idle trees may hold; the rest stay for the machine's `landing` trees,
/// which tip verification, foreground landing gates and scheduled native sweeps use. With one
/// reserved slot, a busy machine's landing trees cleared each other's build directories before
/// every build (85 clears and 41.6 core-hours of cold builds from Dec 15 to Dec 18, 2026), so
/// 6 or more slots reserve at least two. A machine with four landing trees kept clearing them
/// with two: 49 clears in the 32 hours to Dec 23, 2026, after which its overdue sweeps built
/// from nothing each turn or waited up to 11 minutes for a slot. So each landing tree has a
/// slot, up to half of them all.
/// A machine with only one slot shares it, so ticket work can still build there.
fn ordinary_limit(total: u32, landing: usize) -> u32 {
    let reserved = if total >= 6 {
        u32::try_from(landing)
            .unwrap_or(u32::MAX)
            .clamp(2, total / 2)
    } else {
        1
    };
    total.saturating_sub(reserved).max(1)
}

/// Only idle jobs that can be stopped through their owner may borrow the reserved slots.
/// Otherwise a full set of ticket caches can keep every warm tree out of reach of audits.
pub(super) fn idle_needs_ordinary_slot(holder: Option<&str>, owned: bool) -> bool {
    crate::idle::is_idle_holder(holder) && !(owned && crate::idle::is_stoppable_holder(holder))
}

fn uses_ordinary_slot(row: &rows::Tree) -> bool {
    row.kind == Kind::Ticket.as_str()
        || idle_needs_ordinary_slot(row.ticket.as_deref(), row.owner.is_some())
}

/// The lock stays beside the checkout, so an output cleanup or a reset cannot unlink it.
/// A supervisor holds it shared until its command exits, including over daemon restarts.
pub(crate) fn command_lock(tree: &Path) -> io::Result<File> {
    let name = tree
        .file_name()
        .ok_or_else(|| io::Error::other("tree has no name"))?;
    let mut lock = std::ffi::OsString::from(".");
    lock.push(name);
    lock.push(".commands.lock");
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(tree.with_file_name(lock))
}

pub(super) fn try_exclusive(path: &Path) -> io::Result<Option<File>> {
    let lock = command_lock(path)?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(lock)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(error)) => Err(error),
    }
}

/// Tell a check that obtained its products before they were changed to verify them again
/// before running. The exclusive lock orders each change against commands using the products.
pub(super) fn invalidate_artifacts(lock: &mut File) -> io::Result<()> {
    lock.seek(SeekFrom::End(0))?;
    lock.write_all(b"x")
}

impl Trees {
    /// Commands across the first restart still run under their original supervisor.
    pub(crate) fn remember_supervised_commands(&self, runs: &[Run]) {
        let mut legacy = Vec::new();
        for run in runs {
            if let Some(spec) = run.spec() {
                if spec.tree_path.is_some() {
                    self.remember_supervised_command(run, &spec);
                } else if run.is_running() {
                    legacy.push((spec.cwd, run.clone()));
                }
            }
        }
        self.lock().build_space.legacy_commands = legacy;
    }

    pub(super) fn legacy_command_in(locked: &Locked, tree: &Path) -> bool {
        Self::legacy_command(locked, tree).is_some()
    }

    pub(super) fn has_build_slot(locked: &Locked, tree: &TreeId) -> bool {
        locked.build_space.active.contains_key(tree)
    }

    fn legacy_command<'a>(locked: &'a Locked, tree: &Path) -> Option<&'a Run> {
        locked
            .build_space
            .legacy_commands
            .iter()
            .find(|(cwd, run)| cwd.starts_with(tree) && run.is_running())
            .map(|(_, run)| run)
    }

    pub(super) fn tree_processes_clear(&self, tree: &TreeId, path: &Path) -> io::Result<bool> {
        Ok(self.tree_occupants(tree, path)?.is_empty())
    }

    /// The processes that keep `tree` from being cleaned or reset (see [`occupancy`]).
    pub(super) fn tree_occupants(&self, tree: &TreeId, path: &Path) -> io::Result<Vec<Occupant>> {
        if !path.exists() {
            return Ok(Vec::new());
        }
        let mut spared = caller_processes(None);
        for activity in self.inner.steps.in_tree(tree, path) {
            spared.extend(activity.work().caller_processes);
        }
        if let Some(current) = crate::steps::current() {
            spared.extend(current.work().caller_processes);
        }
        let ignite = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.file_name().map(ToOwned::to_owned));
        let machine = occupancy::Machine {
            parent: &|pid| Native.parent(pid),
            group: &|pid| Native.group(pid),
            client: &|occupant| {
                let name = occupant.executable.as_deref().and_then(Path::file_name);
                ignite.is_some() && name == ignite.as_deref()
            },
            own_group: Native.group(std::process::id()),
        };
        let canonical = ignite_os::paths::canonicalize(path).unwrap_or_else(|_| path.to_owned());
        Ok(occupancy::blocking(
            &canonical,
            Native.occupants(path)?,
            spared,
            &machine,
        ))
    }

    pub(crate) fn build_service(&self) -> std::sync::Arc<dyn ignite_core::traits::Builds> {
        self.inner.builds.clone()
    }

    pub(crate) fn build_control(&self) -> TreeBuildControl {
        TreeBuildControl(std::sync::Arc::downgrade(&self.inner))
    }

    pub(crate) fn fleet_notice(&self) -> Option<FleetNotice> {
        crate::fleet_notice::read(&self.lock().db)
    }

    pub(crate) fn build_volume(&self) -> (PathBuf, TreeSettings) {
        let locked = self.lock();
        (
            self.root_in(&locked.db),
            crate::fleet_notice::read(&locked.db).map_or_else(TreeSettings::default, |n| n.trees),
        )
    }

    pub(crate) fn build_disk_has_room(&self) -> bool {
        let (root, settings) = self.build_volume();
        volume_space(&root).is_none_or(|disk| disk.available >= ceiling_bytes(&settings) / 2)
    }

    /// The directories that hold what builds of the tree made.
    pub(super) fn directories(&self, locked: &Locked, row: &rows::Tree) -> Vec<PathBuf> {
        let mut outputs = self.config().compiled_outputs.get().as_ref().clone();
        if let Ok(tree) = disk::id_of(row)
            && let Some(known) = locked.build_space.outputs.get(&tree)
        {
            outputs.extend(known.iter().cloned());
        }
        let path = Path::new(&row.path);
        let mut dirs = disk::directories(path, &outputs);
        // The programs copied from the outputs for checks are deleted and measured with them.
        dirs.push(crate::build::programs::directory(path));
        dirs
    }

    pub(super) fn occupied(&self, locked: &Locked, row: &rows::Tree) -> bool {
        disk::id_of(row).is_ok_and(|id| locked.build_space.active.contains_key(&id))
            || self
                .directories(locked, row)
                .iter()
                .any(|dir| fs::symlink_metadata(dir).is_ok())
    }

    pub(crate) fn build_slots(&self) -> BuildSlots {
        self.slot_availability().0
    }

    pub(super) fn slot_availability(&self) -> (BuildSlots, u32, BTreeSet<TicketId>) {
        let locked = self.lock();
        let total = self.configured_slots(&locked);
        let mut holders = BTreeSet::new();
        let (free, ordinary_free) = store::all(&locked.db).map_or((0, 0), |rows| {
            let extra = self.verification_slot(
                &locked,
                rows.iter().filter(|row| self.occupied(&locked, row)),
            );
            let mut unavailable = 0_u32;
            let mut ordinary_unavailable = 0_u32;
            for row in rows {
                if self.occupied(&locked, &row) && !Self::reclaimable(&locked, &row) {
                    unavailable = unavailable.saturating_add(1);
                    if uses_ordinary_slot(&row) {
                        ordinary_unavailable = ordinary_unavailable.saturating_add(1);
                    }
                    if row.kind == Kind::Ticket.as_str()
                        && let Some(ticket) = row.ticket.and_then(|id| TicketId::new(id).ok())
                    {
                        holders.insert(ticket);
                    }
                }
            }
            let free = (total + extra).saturating_sub(unavailable);
            (
                free,
                free.min(
                    (ordinary_limit(total, self.landing_count()) + extra)
                        .saturating_sub(ordinary_unavailable),
                ),
            )
        });
        (BuildSlots { total, free }, ordinary_free, holders)
    }

    /// How many build slots past the configured ones the machine has now: one while a tree of
    /// `rows` is leased to a request to verify a staging failure and the free disk is larger
    /// than the tree ceiling, otherwise none. A finished cloud landing waits for the short run
    /// of such a request, and on 2026-12-23 four of them waited 16 to 33 minutes because other
    /// tickets' trees held every slot. The slot is counted for every build while the request's
    /// tree holds output, so the request doesn't take one that another ticket could use.
    fn verification_slot<'a>(
        &self,
        locked: &Locked,
        mut rows: impl Iterator<Item = &'a rows::Tree>,
    ) -> u32 {
        if !rows.any(|row| row.verifies_staging) {
            return 0;
        }
        let settings =
            crate::fleet_notice::read(&locked.db).map_or_else(TreeSettings::default, |n| n.trees);
        let fits = volume_space(&self.root_in(&locked.db))
            .is_some_and(|disk| disk.available > ceiling_bytes(&settings));
        u32::from(fits)
    }

    fn configured_slots(&self, locked: &Locked) -> u32 {
        let root = self.root_in(&locked.db);
        let settings =
            crate::fleet_notice::read(&locked.db).map_or_else(TreeSettings::default, |n| n.trees);
        configured_slots(&root, &settings)
    }

    /// Idle work can adopt a warm landing tree only if doing so keeps its slot within the
    /// ordinary limit. Cold idle leases are checked when they first ask to build.
    pub(super) fn idle_can_take_slot(&self, locked: &Locked, rows: &[rows::Tree]) -> bool {
        let total = self.configured_slots(locked);
        rows.iter()
            .filter(|row| uses_ordinary_slot(row) && self.occupied(locked, row))
            .count()
            < ordinary_limit(total, self.landing_count()) as usize
    }

    pub(super) fn build_directories(&self) -> Result<Vec<Vec<PathBuf>>> {
        let locked = self.lock();
        let rows = store::all(&locked.db).map_err(|error| store_error(&error))?;
        Ok(rows
            .iter()
            .filter(|row| self.occupied(&locked, row))
            .map(|row| self.directories(&locked, row))
            .collect())
    }

    pub(crate) fn is_compiled_output(&self, output: &Path) -> bool {
        self.config()
            .compiled_outputs
            .get()
            .iter()
            .any(|dir| Path::new(dir) == output)
    }

    pub(crate) fn create_build_output(tree: &TreeId, path: &Path, output: &Path) -> Result<()> {
        let dirs = disk::directories(
            path,
            &BTreeSet::from([output.to_string_lossy().into_owned()]),
        );
        let Some(dir) = dirs.first() else {
            return Err(Error::Invalid(format!(
                "unsafe output path in {tree}: {}",
                output.display()
            )));
        };
        if fs::symlink_metadata(dir).is_ok_and(|meta| !meta.is_dir()) {
            return Err(Error::Invalid(format!(
                "{} is not a build directory",
                dir.display()
            )));
        }
        fs::create_dir_all(dir)?;
        Ok(())
    }

    pub(crate) fn last_build_cleanup(&self) -> Option<String> {
        self.lock()
            .build_space
            .last_cleanup
            .as_ref()
            .map(|(_, text)| text.clone())
    }

    pub(crate) fn last_disk_cleanup_at(&self) -> Option<Timestamp> {
        self.lock()
            .build_space
            .last_cleanup
            .as_ref()
            .map(|&(at, _)| at)
    }

    pub(super) fn reclaimable(locked: &Locked, row: &rows::Tree) -> bool {
        (row.state == store::State::Free.as_str()
            || super::reset::is_unheld_lease(row, &locked.vanished))
            && !disk::id_of(row).is_ok_and(|id| locked.build_space.active.contains_key(&id))
            && !Seeding::involves(Path::new(&row.path))
            && !Self::legacy_command_in(locked, Path::new(&row.path))
    }

    /// Reserves an existing or empty slot. With `evict`, a build may clear the oldest available
    /// holder. The store reserves that tree through deletion, and other requests still count its
    /// slot until deletion ends.
    pub(crate) fn take_build_slot(
        &self,
        tree: &TreeId,
        outputs: &[String],
        evict: bool,
    ) -> Result<Option<BuildSlot>> {
        self.take_build_slot_sparing(tree, outputs, evict, &BTreeSet::new())
    }

    /// [`Trees::take_build_slot`], never clearing a tree named in `spare`: a seed spares the
    /// tree it is about to copy.
    pub(super) fn take_build_slot_sparing(
        &self,
        tree: &TreeId,
        outputs: &[String],
        evict: bool,
        spare: &BTreeSet<String>,
    ) -> Result<Option<BuildSlot>> {
        let (root, settings) = self.build_volume();
        let total = configured_slots(&root, &settings);
        self.take_slot_sparing(tree, outputs, evict, total, spare)
    }

    #[cfg(test)]
    pub(super) fn take_slot(
        &self,
        tree: &TreeId,
        outputs: &[String],
        evict: bool,
        total: u32,
    ) -> Result<Option<BuildSlot>> {
        self.take_slot_sparing(tree, outputs, evict, total, &BTreeSet::new())
    }

    fn take_slot_sparing(
        &self,
        tree: &TreeId,
        outputs: &[String],
        evict: bool,
        total: u32,
        spare: &BTreeSet<String>,
    ) -> Result<Option<BuildSlot>> {
        loop {
            let candidate = {
                let mut locked = self.lock();
                let mut rows = store::all(&locked.db).map_err(|error| store_error(&error))?;
                let row = rows
                    .iter()
                    .find(|row| row.id == tree.as_str())
                    .ok_or_else(|| Error::NotFound(format!("build tree {tree}")))?;
                if ![
                    store::State::Leased,
                    store::State::Landing,
                    store::State::Prebuilding,
                ]
                .iter()
                .any(|state| row.state == state.as_str())
                {
                    return Err(Error::Conflict(format!(
                        "build tree {tree} is {}",
                        row.state
                    )));
                }
                locked
                    .build_space
                    .outputs
                    .entry(tree.clone())
                    .or_default()
                    .extend(outputs.iter().cloned());
                let held = self.occupied(&locked, row);
                // A ticket the emergency lets land may also take the reserved slot (`freeze`).
                let urgent = self.may_land_in_emergency(&locked, row);
                let ordinary = uses_ordinary_slot(row) && !urgent;
                let ticket = row.ticket.clone().unwrap_or_default();
                rows.retain(|row| row.id == tree.as_str() || self.occupied(&locked, row));
                let extra = self.verification_slot(&locked, rows.iter());
                rows.retain(|row| held || row.id != tree.as_str());
                let ordinary_full = ordinary
                    && rows.iter().filter(|row| uses_ordinary_slot(row)).count()
                        >= (ordinary_limit(total, self.landing_count()) + extra) as usize;
                if held
                    || (!locked.build_space.reclaiming
                        && !ordinary_full
                        && rows.len() < (total + extra) as usize)
                {
                    *locked.build_space.active.entry(tree.clone()).or_default() += 1;
                    return Ok(Some(BuildSlot {
                        trees: self.clone(),
                        tree: tree.clone(),
                    }));
                }
                if !evict || locked.build_space.reclaiming {
                    return Ok(None);
                }
                let Some(candidate) =
                    self.reclaim_candidate(&mut locked, &mut rows, ordinary_full, spare)?
                else {
                    // A repair can have a free checkout but still need the audit's slot.
                    // Retry admission after the owner stops and releases its outputs.
                    if !ordinary
                        && !crate::idle::is_idle_holder(Some(&ticket))
                        && self.stop_audit_for(&ticket, rows.iter()).is_some()
                    {
                        return Ok(None);
                    }
                    if urgent
                        && let Some(frozen) = self.frozen_eviction(&mut locked, &rows, &ticket)?
                    {
                        drop(locked);
                        self.evict_frozen(frozen)?;
                        continue;
                    }
                    return Ok(None);
                };
                candidate
            };
            self.finish_reclaim(candidate, "a build slot")?;
        }
    }

    /// Measures the tree's outputs again after a command wrote them. Only a later build in this
    /// tree waits for the measurement.
    pub(crate) fn measure_build(&self, tree: &TreeId, output: Option<PathBuf>) {
        let mut locked = self.lock();
        let Ok(Some(row)) = store::get(&locked.db, tree.as_str()) else {
            return;
        };
        let dirs = self.directories(&locked, &row);
        if let Err(error) = sizing::start(&mut locked, tree, dirs, output) {
            eprintln!("ignite: cannot measure the build outputs of {tree} yet: {error}");
        }
    }
}
