//! Enforcing a tree's build output ceiling and disk headroom before a build starts.

use std::collections::BTreeSet;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::ids::TreeId;
use ignite_core::traits::{Error, Result};
use ignite_store::local::{builds, rows, trees as store};

use crate::build::{DiskRoom, Refusal, Use, deferred_wait, outputs_overlap, try_outputs};

use super::super::seed::tree_locks;
use super::super::{Kind, Seeding, Trees, disk, head, store_error};
use super::{command_lock, describe_occupant, invalidate_artifacts, try_exclusive};

/// Minimum free disk space a single-tree checkout (`checkout_only`, such as a cloud container)
/// keeps before build preparation reclaims outputs. Above this threshold, the single tree may
/// keep its unpacked build pack and active Cargo incremental caches even when they exceed the
/// nominal per-tree ceiling.
///
/// It is the room that a warm build with no measured growth reserves (`WARM_FALLBACK_SHARE` in
/// `build/growth.rs`): a quarter of the 40 GB ceiling. The caches of the five products that an
/// engine change builds take 19 GB, and a container has about 25 GB beside its unpacked pack.
/// At 15 GB, each check therefore deleted most of the caches that its next builds needed.
pub(crate) const CLOUD_HEADROOM_BYTES: u64 = 10 * BYTES_PER_GB;
/// Let short commands finish before refusing a build that needs the only checkout cleaned.
const CHECKOUT_CLEANUP_WAIT_S: f64 = 30.0;

impl Trees {
    /// Clean only when the recorded build exceeded the ceiling, or when a single-tree checkout
    /// is below its disk headroom threshold. On restart (or after a seed) get a baseline from
    /// this tree before writing more output to it. `growth` is what recent builds of the product
    /// added to the disk, or 0 when too few were measured.
    pub(crate) fn prepare_build(
        &self,
        tree: &TreeId,
        ceiling: u64,
        growth: u64,
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<(), Refusal> {
        if self.inner.config.checkout_only {
            return self.prepare_checkout_build(
                tree,
                ceiling,
                probe.available(&self.inner.config.repo),
                (self.inner.config.checkout_headroom, growth),
                probe,
                stopped,
            );
        }
        let (root, _) = self.build_volume();
        let available = probe.available(&root);
        let has_headroom = available.is_none_or(|free| free >= ceiling);
        let size = if has_headroom {
            disk::Size::Private
        } else {
            disk::Size::Logical
        };
        let mode = if has_headroom {
            disk::CleanupMode::Routine
        } else {
            disk::CleanupMode::DiskPressure
        };
        let volume = available.map(|free| VolumeRoom {
            free,
            ceiling,
            growth,
        });
        self.prepare_build_for_mode(
            tree,
            ceiling,
            has_headroom,
            size,
            mode,
            None,
            volume,
            probe,
            stopped,
        )
    }

    /// Prepares a single-tree checkout (`checkout_only`, such as a cloud container) for a build.
    ///
    /// Because no other tree shares the volume, routine cleanup is driven by actual free disk
    /// space rather than the nominal per-tree `ceiling`: while at least `headroom` bytes are
    /// free, active Cargo incremental caches stay intact even when the unpacked build pack and
    /// caches exceed `ceiling`. When free space drops below `headroom`, cleanup reclaims enough
    /// output bytes to restore `headroom` plus a 20% buffer so the next build does not trigger
    /// cleanup again immediately. If the volume's free space cannot be read, falls back to the
    /// nominal `ceiling`.
    ///
    /// Only replaced outputs and incremental caches go for the full headroom. Whole profiles go
    /// while less than half of it is free, or less than the build's measured `growth`
    /// ([`CheckoutRoom::builds_deficit`]), because the next build has to compile them again.
    ///
    /// While another command uses the tree, only incremental caches that no build is using go,
    /// and the build then starts if half of `headroom` is free ([`CheckoutRoom::fits_busy`]).
    /// A cleanup that waited for the tree to be idle held the next build of a cloud gate for as
    /// long as its interface checks ran, four to five minutes, with 7.8 to 9.1 GB free.
    /// Below half the headroom, the build refuses to start if the checkout stays busy for
    /// 30 seconds, and says that a reader was in the way ([`Refusal::Busy`]). Starting with too
    /// little room can fill the disk during the build.
    pub(in crate::trees) fn prepare_checkout_build(
        &self,
        tree: &TreeId,
        ceiling: u64,
        available: Option<u64>,
        (headroom, growth): (u64, u64),
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<(), Refusal> {
        let Some(free) = available else {
            return self.prepare_build_for_mode(
                tree,
                ceiling,
                true,
                disk::Size::Private,
                disk::CleanupMode::Routine,
                None,
                None,
                probe,
                stopped,
            );
        };
        if free >= headroom {
            self.lock().build_space.deferred.remove(tree);
            return Ok(());
        }
        self.prepare_build_for_mode(
            tree,
            ceiling,
            false,
            disk::Size::Logical,
            // `CheckoutRoom::mode` sets `keep` once the outputs are measured.
            disk::CleanupMode::Headroom { keep: 0 },
            Some(CheckoutRoom {
                free,
                headroom,
                growth,
            }),
            None,
            probe,
            stopped,
        )
    }

    /// Defers cleanup when another command is using the tree and neither the tree nor the
    /// volume is close to its limit, so concurrent builds in one tree and active `ignite run`
    /// commands do not serialize behind an exclusive cleanup lock. It defers for at most
    /// [`DEFERRAL_SECONDS`] after the first deferral: in December 2026 a tree on a Linux
    /// machine that was never idle grew to 124 GB against its 100 GB ceiling without a cleanup.
    #[cfg(test)]
    pub(in crate::trees) fn prepare_build_with_headroom(
        &self,
        tree: &TreeId,
        ceiling: u64,
        has_headroom: bool,
        size: disk::Size,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<(), Refusal> {
        let mode = if has_headroom {
            disk::CleanupMode::Routine
        } else {
            disk::CleanupMode::DiskPressure
        };
        self.prepare_build_for_mode(
            tree,
            ceiling,
            has_headroom,
            size,
            mode,
            None,
            None,
            &crate::build::NativeRoom,
            stopped,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_build_for_mode(
        &self,
        tree: &TreeId,
        ceiling: u64,
        has_headroom: bool,
        size: disk::Size,
        mode: disk::CleanupMode,
        room: Option<CheckoutRoom>,
        volume: Option<VolumeRoom>,
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<(), Refusal> {
        let (row, dirs) = {
            let locked = self.lock();
            let row = store::get(&locked.db, tree.as_str())
                .map_err(|error| store_error(&error))?
                .ok_or_else(|| Error::NotFound(format!("build tree {tree}")))?;
            let dirs = self.directories(&locked, &row);
            (row, dirs)
        };
        let (sizing, measured) = self.wait_for_sizing(tree, &dirs, stopped)?;
        // Shared blocks can still fill the volume. Keep the logical ceiling as the
        // fallback when available space says the machine is under disk pressure.
        let (has_headroom, size, mode, volume, bytes) = self.resolve_volume_headroom(
            tree,
            ceiling,
            (has_headroom, size, mode),
            (room.is_some(), volume),
            &measured,
            probe,
            stopped,
        );
        let limit = room.map_or(ceiling, |room| bytes.saturating_sub(room.deficit()));
        let mode = room.map_or(mode, |room| room.mode(bytes));
        if bytes <= limit {
            self.lock().build_space.deferred.remove(tree);
            return Ok(());
        }
        // A tree that is always busy, such as one whose agent or landing keeps several builds
        // running, would otherwise put off its cleanup until it reached the hard ceiling.
        let now = self.inner.clock.now();
        let since = *self
            .lock()
            .build_space
            .deferred
            .entry(tree.clone())
            .or_insert(now);
        let is_landing = row.kind == Kind::Landing.as_str();
        // A cleanup that would keep the builds in use is not worth waiting for either.
        let keep_builds = matches!(mode, disk::CleanupMode::Routine) && self.builds_in_use(&row)?;
        let mode = if keep_builds {
            disk::CleanupMode::KeepBuilds {
                hard: hard_ceiling(limit),
            }
        } else {
            mode
        };
        let within_deferral = keep_builds || now.seconds_since(since) < DEFERRAL_SECONDS;
        let may_defer = bytes <= hard_ceiling(limit) && has_headroom && within_deferral;
        let busy_trim = BusyTrim {
            bytes,
            private: measured.private,
            limit,
            hard: hard_ceiling(limit),
            has_headroom,
            defer_when_fits: is_landing || within_deferral,
            volume,
        };
        let Some(mut guard) =
            self.guard_for_cleanup(tree, &row, may_defer, room, busy_trim, probe, stopped)?
        else {
            return Ok(());
        };
        // The cleanup changes what the tree holds, so the next build measures it again.
        self.forget_sizing(tree, &sizing);
        let dirs = self.directories(&self.lock(), &row);
        self.lock().build_space.deferred.remove(tree);
        // Another build may have freed enough space while this one waited for the lock.
        // Check the volume before measuring the targets again, then use the current deficit.
        let room = room.map(|mut room| {
            room.free = probe.available(Path::new(&row.path)).unwrap_or(room.free);
            room
        });
        if room.is_some_and(|room| room.free >= room.headroom) {
            return Ok(());
        }
        let bytes = size.measure(&dirs)?;
        let limit = room.map_or(limit, |room| bytes.saturating_sub(room.deficit()));
        if bytes <= limit {
            return Ok(());
        }
        let mode = room.map_or(mode, |room| room.mode(bytes));
        let released = self.clean_build_outputs(
            tree,
            &dirs,
            &measured.fingerprints,
            (bytes, limit, size, mode),
            &mut guard,
        )?;
        if let Some(room) = room {
            // A shortfall after every safe pass leaves nothing for admission's trim to find.
            // An attempt that met its target can still have useful caches left to trim.
            let exhausted = released < bytes - limit;
            let free = exhausted.then(|| {
                probe
                    .available(Path::new(&row.path))
                    .unwrap_or_else(|| room.free.saturating_add(released))
            });
            self.record_trim(tree, free, &dirs);
        }
        Ok(())
    }

    fn wait_for_sizing(
        &self,
        tree: &TreeId,
        dirs: &[PathBuf],
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<
        (
            std::sync::Arc<super::sizing::Sizing>,
            std::sync::Arc<disk::Measurement>,
        ),
        Refusal,
    > {
        let sizing = self.sizing(tree, dirs.to_vec())?;
        let measured = loop {
            match sizing.wait(Duration::from_millis(250)) {
                Some(Ok(measured)) => break measured,
                Some(Err(_)) => {
                    self.forget_sizing(tree, &sizing);
                    break std::sync::Arc::new(disk::Measurement::read(dirs, None)?);
                }
                None if stopped() => {
                    return Err(Refusal::Failed(Error::Conflict(format!(
                        "stopped waiting for the size of {tree}'s build outputs"
                    ))));
                }
                None => (),
            }
        };
        Ok((sizing, measured))
    }

    /// Cleans and records the outputs while the caller holds the exclusive command lock.
    fn clean_build_outputs(
        &self,
        tree: &TreeId,
        dirs: &[PathBuf],
        used: &BTreeSet<PathBuf>,
        (before, limit, size, mode): (u64, u64, disk::Size, disk::CleanupMode),
        guard: &mut File,
    ) -> Result<u64> {
        let step_label = match mode {
            disk::CleanupMode::Headroom { .. } => format!("cleaning {tree} under disk pressure"),
            disk::CleanupMode::Routine
            | disk::CleanupMode::KeepBuilds { .. }
            | disk::CleanupMode::DiskPressure => {
                format!("cleaning {tree} under its build ceiling")
            }
        };
        let _step = crate::steps::during(step_label);
        let reason = match mode {
            disk::CleanupMode::Headroom { .. } => "to restore disk headroom",
            disk::CleanupMode::Routine
            | disk::CleanupMode::KeepBuilds { .. }
            | disk::CleanupMode::DiskPressure => "to enforce the build ceiling",
        };
        let mut passes = Vec::new();
        let mut released = 0_u64;
        let mut result = None;
        self.releasing_outputs(&mut || {
            result = Some(disk::clean(
                dirs,
                (before, limit),
                used,
                size,
                mode,
                || self.invalidate_outputs(tree, guard),
                |stage, bytes| {
                    passes.push(stage);
                    released = released.saturating_add(bytes);
                    self.report_cleanup(format!(
                        "cleaned {stage} in {tree} {reason} ({bytes} bytes)"
                    ));
                },
            ));
        });
        let family = (!passes.is_empty()).then(|| passes.join(","));
        // A tree that keeps its builds can have nothing left to trim at each of a round's builds.
        if family.is_some() || !matches!(mode, disk::CleanupMode::KeepBuilds { .. }) {
            self.record_tree_event(&self.lock(), tree, "clean", family, Some(released), None);
        }
        result.transpose()?;
        Ok(released)
    }

    /// Whether `row` is a landing tree that holds a build of the commit it has checked out, which
    /// the gate or tip round there may still need. On December 24, 2026 the first round of train
    /// 35 built a test product at 3:20 AM Pacific, a cleanup at 3:33 AM deleted it, and the round
    /// spent 330 seconds building it again at 4:18 AM, before the one check that used it. The
    /// first build at another commit cleans the tree in full.
    fn builds_in_use(&self, row: &rows::Tree) -> Result<bool> {
        if row.kind != Kind::Landing.as_str() {
            return Ok(false);
        }
        let Some(at) = head::commit_at(Path::new(&row.path)) else {
            return Ok(false);
        };
        let recorded = builds::all(&self.lock().db).map_err(|error| store_error(&error))?;
        Ok(recorded.iter().any(|build| {
            build.tree == row.id
                && build.outcome == builds::HELD
                && build.built_commit.as_deref() == Some(at.as_str())
        }))
    }

    /// The exclusive command lock for a cleanup, or `None` when the build goes ahead without one
    /// because another command uses the tree: when it `may_defer`, or when the checkout or shared
    /// volume still has room for a build once unused incremental caches are gone. Otherwise waits
    /// for the lock.
    #[allow(clippy::too_many_arguments)]
    fn guard_for_cleanup(
        &self,
        tree: &TreeId,
        row: &rows::Tree,
        may_defer: bool,
        room: Option<CheckoutRoom>,
        busy_trim: BusyTrim,
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<Option<File>, Refusal> {
        if let CleanupLock::Acquired(guard) = self.probe_cleanup_lock(tree, row, "")? {
            return Ok(Some(guard));
        }
        if may_defer {
            return Ok(None);
        }
        if let Some(room) = room {
            let released = self.trim_busy_checkout(tree, row, room.deficit())?;
            if room.fits_busy(released) {
                self.lock().build_space.deferred.remove(tree);
                return Ok(None);
            }
        } else {
            let deficit = busy_trim.bytes.saturating_sub(busy_trim.limit);
            let released = self.trim_busy_checkout(tree, row, deficit)?;
            let remaining = busy_trim.bytes.saturating_sub(released);
            let remaining_private = busy_trim.private.saturating_sub(released);
            if remaining <= busy_trim.limit {
                self.lock().build_space.deferred.remove(tree);
                return Ok(None);
            }
            if busy_trim.has_headroom && remaining <= busy_trim.hard && busy_trim.defer_when_fits {
                return Ok(None);
            }
            if !busy_trim.has_headroom
                && busy_trim.defer_when_fits
                && remaining_private <= busy_trim.hard
                && busy_trim.volume.is_some_and(|vol| vol.fits_busy(released))
            {
                return Ok(None);
            }
        }
        let limit = self
            .inner
            .config
            .checkout_only
            .then_some(CHECKOUT_CLEANUP_WAIT_S);
        self.lock_for_cleanup(tree, row, (limit, false), probe, stopped)
            .map(Some)
    }

    /// Deletes up to `needed` bytes of incremental caches in `tree` that no build is using,
    /// without waiting for commands that hold the tree. Returns the bytes freed.
    pub(crate) fn reclaim_busy_caches(&self, tree: &TreeId, needed: u64) -> Result<u64> {
        if needed == 0 {
            return Ok(0);
        }
        let row = self.row(tree)?;
        self.trim_busy_checkout(tree, &row, needed)
    }

    /// Deletes up to `needed` bytes of incremental caches that no build is using, without
    /// waiting for the commands that use the tree. Recorded builds stay usable. Returns the
    /// bytes freed.
    fn trim_busy_checkout(&self, tree: &TreeId, row: &rows::Tree, needed: u64) -> Result<u64> {
        let path = Path::new(&row.path);
        // A directory copy replaces whole target directories, and holds no command lock.
        if Seeding::involves(path) {
            return Ok(0);
        }
        // The shared lock keeps out a cleanup of the whole tree, which needs it exclusively.
        let lock = command_lock(path)?;
        match lock.try_lock_shared() {
            Ok(()) => (),
            Err(TryLockError::WouldBlock) => return Ok(0),
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
        let dirs = self.directories(&self.lock(), row);
        if !dirs
            .iter()
            .flat_map(|dir| disk::profile_dirs(dir))
            .any(|profile| profile.join("incremental").is_dir())
        {
            return Ok(0);
        }
        let _step = crate::steps::during(format!("trimming unused caches in {tree}"));
        let mut passes = Vec::new();
        let mut result = None;
        self.releasing_outputs(&mut || {
            result = Some(disk::reclaim_unused_caches(
                &dirs,
                needed,
                |stage, bytes| {
                    passes.push(stage);
                    self.report_cleanup(format!(
                        "cleaned {stage} in {tree} beside a running command ({bytes} bytes)"
                    ));
                },
            ));
        });
        let released = result.transpose()?.unwrap_or_default();
        if released > 0 {
            self.lock().build_space.sizes.remove(tree);
            self.freed_beside_trim(tree, released);
            let family = Some(passes.join(","));
            self.record_tree_event(&self.lock(), tree, "clean", family, Some(released), None);
        }
        Ok(released)
    }

    /// Deletes the output directory `output` of `tree`, unless a command uses it. Other commands
    /// may run in the tree meanwhile: a command that uses `output` holds its lock, and Cargo
    /// holds the locks in its profiles. A check that was told its products are built, and has
    /// yet to take their locks, sees the changed command lock and asks again. Returns the bytes
    /// freed, or 0 when `output` is absent or in use.
    pub(crate) fn discard_output(&self, tree: &TreeId, output: &str) -> Result<u64> {
        let Some(path) = self.path(tree) else {
            return Ok(0);
        };
        if Seeding::involves(&path) {
            return Ok(0);
        }
        // The shared lock keeps out a cleanup of the whole tree, which needs it exclusively.
        let mut lock = command_lock(&path)?;
        match lock.try_lock_shared() {
            Ok(()) => (),
            Err(TryLockError::WouldBlock) => return Ok(0),
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
        let name = [output.to_owned()];
        let Some(dir) = disk::directories(&path, &name.clone().into())
            .pop()
            .filter(|dir| std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.is_dir()))
        else {
            return Ok(0);
        };
        // A build may hold the lock of a parent or child of the directory being removed.
        let overlapping = self.config().compiled_outputs.get();
        let locks: Vec<_> = overlapping
            .iter()
            .filter(|dir| outputs_overlap(dir, output))
            .cloned()
            .chain(name)
            .collect();
        let Some(_unused) = try_outputs(&path, Some(&locks), &Use::Replace)? else {
            return Ok(0);
        };
        let Some(_no_cargo) = tree_locks(&disk::profile_dirs(&dir))? else {
            return Ok(0);
        };
        let _step = crate::steps::during(format!("discarding {output} in {tree} for disk space"));
        let bytes = disk::Size::Logical.measure(std::slice::from_ref(&dir))?;
        self.invalidate_outputs(tree, &mut lock)?;
        let mut removed = Ok(());
        self.releasing_outputs(&mut || removed = disk::remove_output(&dir));
        removed?;
        self.freed_beside_trim(tree, bytes);
        self.report_cleanup(format!(
            "discarded {output} in {tree} to keep incremental caches ({bytes} bytes)"
        ));
        let family = Some("idle compiler outputs".to_owned());
        self.record_tree_event(&self.lock(), tree, "clean", family, Some(bytes), None);
        Ok(bytes)
    }

    /// Runs a deletion of build outputs so that running builds' reservations allow for it.
    pub(in crate::trees) fn releasing_outputs(&self, delete: &mut dyn FnMut()) {
        let (volume, _) = self.build_volume();
        self.inner.builds.releasing(&volume, delete);
    }

    /// Makes cached builds check their outputs again before any deletion can take effect.
    pub(in crate::trees) fn invalidate_outputs(
        &self,
        tree: &TreeId,
        guard: &mut File,
    ) -> Result<()> {
        invalidate_artifacts(guard)?;
        self.inner.builds.forget(tree);
        let mut locked = self.lock();
        locked.build_space.sizes.remove(tree);
        if let Some(mut current) =
            store::get(&locked.db, tree.as_str()).map_err(|error| store_error(&error))?
        {
            current.built_commit = None;
            store::upsert(&locked.db, &current).map_err(|error| store_error(&error))?;
        }
        Ok(())
    }

    pub(in crate::trees) fn probe_cleanup_lock(
        &self,
        tree: &TreeId,
        row: &rows::Tree,
        lease_owner: &str,
    ) -> Result<CleanupLock> {
        let path = Path::new(&row.path);
        let legacy = Self::legacy_command(&self.lock(), path).cloned();
        let mut command = None;
        let blocker = if Seeding::involves(path) {
            "a build directory copy".to_owned()
        } else if let Some(run) = legacy {
            format!("supervised run {}", run.dir().display())
        } else {
            let guard = try_exclusive(path)?;
            if guard.is_none() {
                command = self.command_owner(path);
            }
            // A check's record says which family holds the tree. Its processes do not.
            let users = guard.is_none().then(|| crate::build::holders::users(path));
            if let Some(users) = users.flatten() {
                users
            } else if let Some(command) = &command {
                command.description.clone()
            } else {
                let occupants = self.tree_occupants(tree, path)?;
                match (guard, occupants.as_slice()) {
                    (Some(guard), []) => return Ok(CleanupLock::Acquired(guard)),
                    (None, []) => "the shared tree command lock".to_owned(),
                    (_, processes) => processes
                        .iter()
                        .map(describe_occupant)
                        .collect::<Vec<_>>()
                        .join(", "),
                }
            }
        };
        Ok(CleanupLock::Busy {
            reason: format!("{blocker} before cleaning build outputs in {tree}{lease_owner}"),
            progress: command.map(|command| command.progress),
        })
    }

    /// Waits until no command uses `tree`, for at most `limit` seconds, for a deferred build that
    /// needs outputs there deleted. Holds nothing afterwards.
    pub(crate) fn wait_for_readers(
        &self,
        tree: &TreeId,
        limit: f64,
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<(), Refusal> {
        let row = self.row(tree)?;
        self.lock_for_cleanup(tree, &row, (Some(limit), true), probe, stopped)
            .map(drop)
    }

    /// Waits until an over-ceiling tree is safe to clean, naming the command in its way. Refuses
    /// after `limit` seconds, if there is one. The wait's text says whether the build is
    /// `deferred`.
    fn lock_for_cleanup(
        &self,
        tree: &TreeId,
        row: &rows::Tree,
        (limit, deferred): (Option<f64>, bool),
        probe: &dyn DiskRoom,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<File, Refusal> {
        let mut waiting: Option<crate::steps::Waiting> = None;
        let mut blocked_since = None;
        let lease_owner = row
            .owner
            .as_deref()
            .map_or_else(String::new, |owner| format!(", leased to {owner}"));
        loop {
            if stopped() {
                return Err(Refusal::Failed(Error::Conflict(format!(
                    "stopped waiting to clean the build outputs in {tree}"
                ))));
            }
            match self.probe_cleanup_lock(tree, row, &lease_owner)? {
                CleanupLock::Acquired(guard) => return Ok(guard),
                CleanupLock::Busy { reason, progress } => {
                    if let Some(limit) = limit {
                        let now = self.inner.clock.now();
                        let since = *blocked_since.get_or_insert(now);
                        if now.seconds_since(since) >= limit {
                            let error =
                                Error::Conflict(format!("waited {limit:.0} seconds for {reason}"));
                            let shortage = None;
                            return Err(Refusal::Busy { error, shortage });
                        }
                    }
                    let reason = if deferred {
                        deferred_wait(&reason)
                    } else {
                        reason
                    };
                    if let Some(waiting) = &waiting {
                        waiting.update(&reason, progress.as_ref(), None);
                    } else {
                        waiting = Some(crate::steps::waited::waiting_with_progress(
                            &reason, progress, None,
                        ));
                    }
                    probe.pause(Duration::from_millis(250));
                }
            }
        }
    }

    pub(in crate::trees) fn report_cleanup(&self, text: String) {
        eprintln!("ignite: {text}");
        self.lock().build_space.last_cleanup = Some((self.inner.clock.now(), text));
    }
}

/// Volume headroom known to `Trees::prepare_build` on a multi-tree machine.
#[derive(Clone, Copy)]
pub(super) struct VolumeRoom {
    pub(super) free: u64,
    ceiling: u64,
    /// The most that recent builds of the product added, or 0 when too few were measured.
    growth: u64,
}

impl VolumeRoom {
    /// Whether a busy tree may defer its exclusive cleanup after trimming unused caches.
    /// Half the tree ceiling matches [`Trees::build_disk_has_room`] and
    /// [`CheckoutRoom::fits_busy`]; `wait_for_room` still gates admission against running builds'
    /// reservations.
    fn fits_busy(self, released: u64) -> bool {
        self.free.saturating_add(released) >= (self.ceiling / 2).max(self.growth)
    }
}

/// Measurements needed to decide whether trimming unused caches avoids waiting for an exclusive
/// cleanup lock on a busy multi-tree checkout.
#[derive(Clone, Copy)]
struct BusyTrim {
    bytes: u64,
    private: u64,
    limit: u64,
    hard: u64,
    has_headroom: bool,
    defer_when_fits: bool,
    volume: Option<VolumeRoom>,
}

/// The free space of a single-tree checkout that is under its headroom.
#[derive(Clone, Copy)]
struct CheckoutRoom {
    free: u64,
    headroom: u64,
    /// The most that recent builds of the product added, or 0 when too few were measured.
    growth: u64,
}

impl CheckoutRoom {
    /// The bytes to delete to have the headroom free, plus a fifth.
    fn deficit(self) -> u64 {
        let target = self.headroom.saturating_add(self.headroom / 5);
        target.saturating_sub(self.free)
    }

    /// How to clean outputs that take `bytes`.
    fn mode(self, bytes: u64) -> disk::CleanupMode {
        disk::CleanupMode::Headroom {
            keep: bytes.saturating_sub(self.builds_deficit()),
        }
    }

    /// The bytes worth deleting compiled builds for: what is missing to have half the headroom
    /// free ([`Self::fits_busy`]) and to admit the build, which is refused with less free than
    /// its measured growth.
    fn builds_deficit(self) -> u64 {
        (self.headroom / 2)
            .max(self.growth)
            .saturating_sub(self.free)
    }

    /// Whether a build may start in a busy tree after `released` bytes were deleted. Half the
    /// 10 GB headroom covers most warm builds: they add 0 to 13 GB, most under 5 GB
    /// (`WARM_FALLBACK_SHARE` in `build/growth.rs`).
    fn fits_busy(self, released: u64) -> bool {
        self.free.saturating_add(released) >= self.headroom / 2
    }
}

pub(in crate::trees) enum CleanupLock {
    Acquired(File),
    Busy {
        reason: String,
        progress: Option<std::sync::Arc<crate::build::BuildProgress>>,
    },
}

/// How long builds may put off cleaning a busy tree over its ceiling before one waits for it.
const DEFERRAL_SECONDS: f64 = 10.0 * 60.0;

fn hard_ceiling(ceiling: u64) -> u64 {
    ceiling.saturating_add(ceiling / 2)
}
