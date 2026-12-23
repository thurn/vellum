//! Enforcing a tree's build output ceiling and disk headroom before a build starts.

use std::fs::File;
use std::path::Path;
use std::sync::mpsc;
use std::thread;

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::ids::TreeId;
use ignite_core::traits::{Error, Result};
use ignite_store::local::{rows, trees as store};

use super::super::{Seeding, Trees, disk, store_error};
use super::{describe_occupant, invalidate_artifacts, try_exclusive, volume_space};

/// Minimum free disk space a single-tree checkout (`checkout_only`, such as a cloud container)
/// keeps before build preparation reclaims outputs. Above this threshold, the single tree may
/// keep its unpacked build pack and active Cargo incremental caches even when they exceed the
/// nominal per-tree ceiling.
///
/// It is the room that a warm build with no measured growth reserves (`WARM_FALLBACK_SHARE` in
/// `build/growth.rs`): a quarter of the 40 GB ceiling. The caches of the five products that an
/// engine change builds take 19 GB, and a container has about 25 GB beside its unpacked pack.
/// At 15 GB, each check therefore deleted most of the caches that its next builds needed.
pub(in crate::trees) const CLOUD_HEADROOM_BYTES: u64 = 10 * BYTES_PER_GB;

impl Trees {
    /// Clean only when the recorded build exceeded the ceiling, or when a single-tree checkout
    /// is below its disk headroom threshold. On restart (or after a seed) get a baseline from
    /// this tree before writing more output to it.
    pub(crate) fn prepare_build(
        &self,
        tree: &TreeId,
        ceiling: u64,
        stopped: &dyn Fn() -> bool,
    ) -> Result<()> {
        let (root, _) = self.build_volume();
        let available = volume_space(&root).map(|disk| disk.available);
        if self.inner.config.checkout_only {
            return self.prepare_checkout_build(
                tree,
                ceiling,
                available,
                self.inner.config.checkout_headroom,
                stopped,
            );
        }
        let has_headroom = available.is_none_or(|free| free >= ceiling);
        let size = if has_headroom {
            disk::Size::Private
        } else {
            disk::Size::Logical
        };
        self.prepare_build_with_headroom(tree, ceiling, has_headroom, size, stopped)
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
    pub(in crate::trees) fn prepare_checkout_build(
        &self,
        tree: &TreeId,
        ceiling: u64,
        available: Option<u64>,
        headroom: u64,
        stopped: &dyn Fn() -> bool,
    ) -> Result<()> {
        let Some(free) = available else {
            return self.prepare_build_with_headroom(
                tree,
                ceiling,
                true,
                disk::Size::Private,
                stopped,
            );
        };
        if free >= headroom {
            self.lock().build_space.deferred.remove(tree);
            return Ok(());
        }
        let deficit = headroom.saturating_add(headroom / 5).saturating_sub(free);
        self.prepare_build_for_mode(
            tree,
            ceiling,
            false,
            disk::Size::Logical,
            disk::CleanupMode::Headroom,
            Some(deficit),
            stopped,
        )
    }

    /// Defers cleanup when another command is using the tree and neither the tree nor the
    /// volume is close to its limit, so concurrent builds in one tree and active `ignite run`
    /// commands do not serialize behind an exclusive cleanup lock. It defers for at most
    /// [`DEFERRAL_SECONDS`] after the first deferral: in December 2026 a tree on a Linux
    /// machine that was never idle grew to 124 GB against its 100 GB ceiling without a cleanup.
    pub(in crate::trees) fn prepare_build_with_headroom(
        &self,
        tree: &TreeId,
        ceiling: u64,
        has_headroom: bool,
        size: disk::Size,
        stopped: &dyn Fn() -> bool,
    ) -> Result<()> {
        let mode = if has_headroom {
            disk::CleanupMode::Routine
        } else {
            disk::CleanupMode::DiskPressure
        };
        self.prepare_build_for_mode(tree, ceiling, has_headroom, size, mode, None, stopped)
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_build_for_mode(
        &self,
        tree: &TreeId,
        ceiling: u64,
        has_headroom: bool,
        size: disk::Size,
        mode: disk::CleanupMode,
        deficit: Option<u64>,
        stopped: &dyn Fn() -> bool,
    ) -> Result<()> {
        let (row, dirs, measured) = {
            let mut locked = self.lock();
            let row = store::get(&locked.db, tree.as_str())
                .map_err(|error| store_error(&error))?
                .ok_or_else(|| Error::NotFound(format!("build tree {tree}")))?;
            let dirs = self.directories(&locked, &row);
            (row, dirs, locked.build_space.measuring.remove(tree))
        };
        let measured = if let Some(receiver) = measured {
            loop {
                match receiver.recv_timeout(std::time::Duration::from_millis(250)) {
                    Ok(measurement) if measurement.bytes.is_ok() => break measurement,
                    Ok(_) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                        break disk::Measurement::read(&dirs, None);
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) if stopped() => {
                        self.lock()
                            .build_space
                            .measuring
                            .entry(tree.clone())
                            .or_insert(receiver);
                        return Err(Error::Conflict(format!(
                            "stopped waiting for the size of {tree}'s build outputs"
                        )));
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => (),
                }
            }
        } else {
            disk::Measurement::read(&dirs, None)
        };
        // Shared blocks can still fill the volume. Keep the logical ceiling as the
        // fallback when available space says the machine is under disk pressure.
        let bytes = match size {
            disk::Size::Private => measured.bytes?,
            disk::Size::Logical => size.measure(&dirs)?,
        };
        let limit = deficit.map_or(ceiling, |deficit| bytes.saturating_sub(deficit));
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
        let may_defer = now.seconds_since(since) < DEFERRAL_SECONDS;
        let mut guard = if bytes <= hard_ceiling(limit) && has_headroom && may_defer {
            match self.probe_cleanup_lock(tree, &row, "")? {
                CleanupLock::Acquired(guard) => guard,
                CleanupLock::Busy { .. } => return Ok(()),
            }
        } else {
            self.lock_for_cleanup(tree, &row, stopped)?
        };
        let dirs = self.directories(&self.lock(), &row);
        self.lock().build_space.deferred.remove(tree);
        // Another build may have cleaned while this one waited for the lock.
        if size.measure(&dirs)? <= limit {
            return Ok(());
        }
        let step_label = match mode {
            disk::CleanupMode::Headroom => format!("cleaning {tree} under disk pressure"),
            disk::CleanupMode::Routine | disk::CleanupMode::DiskPressure => {
                format!("cleaning {tree} under its build ceiling")
            }
        };
        let _step = crate::steps::during(step_label);
        let reason = match mode {
            disk::CleanupMode::Headroom => "to restore disk headroom",
            disk::CleanupMode::Routine | disk::CleanupMode::DiskPressure => {
                "to enforce the build ceiling"
            }
        };
        let mut passes = Vec::new();
        let mut released = 0_u64;
        let result = disk::clean(
            &dirs,
            limit,
            &measured.fingerprints,
            size,
            mode,
            || self.invalidate_outputs(tree, &mut guard),
            |stage, bytes| {
                passes.push(stage);
                released = released.saturating_add(bytes);
                self.report_cleanup(format!(
                    "cleaned {stage} in {tree} {reason} ({bytes} bytes)"
                ));
            },
        );
        let family = (!passes.is_empty()).then(|| passes.join(","));
        self.record_tree_event(&self.lock(), tree, "clean", family, Some(released), None);
        result?;
        Ok(())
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
        locked.build_space.measuring.remove(tree);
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
            if let Some(command) = &command {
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

    /// Waits until an over-ceiling tree is safe to clean, naming the command in its way.
    fn lock_for_cleanup(
        &self,
        tree: &TreeId,
        row: &rows::Tree,
        stopped: &dyn Fn() -> bool,
    ) -> Result<File> {
        let mut waiting: Option<crate::steps::Waiting> = None;
        let lease_owner = row
            .owner
            .as_deref()
            .map_or_else(String::new, |owner| format!(", leased to {owner}"));
        loop {
            if stopped() {
                return Err(Error::Conflict(format!(
                    "stopped waiting to clean the build outputs in {tree}"
                )));
            }
            match self.probe_cleanup_lock(tree, row, &lease_owner)? {
                CleanupLock::Acquired(guard) => return Ok(guard),
                CleanupLock::Busy { reason, progress } => {
                    if let Some(waiting) = &waiting {
                        waiting.update(&reason, progress.as_ref(), None);
                    } else {
                        waiting = Some(crate::steps::waited::waiting_with_progress(
                            &reason, progress, None,
                        ));
                    }
                    thread::sleep(std::time::Duration::from_millis(250));
                }
            }
        }
    }

    pub(in crate::trees) fn report_cleanup(&self, text: String) {
        eprintln!("ignite: {text}");
        self.lock().build_space.last_cleanup = Some((self.inner.clock.now(), text));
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
