//! Disk space for the check commands of a machine with one tree, such as a cloud container.
//!
//! The build manager reserves room for each product it builds (`crate::build::room`), but a
//! family that compiles inside its own command (`compiles_in_adapter`) asks it for nothing. On
//! 2026-12-22 and 2026-12-23 at least four cloud gates ran out of disk while two such commands
//! wrote about 13 GB of incremental caches side by side. No build was asked for, so nothing was
//! cleaned up first. Ignite itself then died printing to its full log, and the gate lost every
//! verdict it was holding.
//!
//! So each family's commands are admitted here first ([`CommandRoom::admit`]). Below the
//! checkout's headroom, the tree's replaced outputs and largest incremental caches go before the
//! command starts. A family that compiles also reserves one headroom, and waits while another
//! compiling family runs if both do not fit. While commands run, free space is read at each poll
//! of their launcher. Under [`STOP_BYTES`] they are all ended while Ignite can still write, so
//! that the gate stores the verdicts it has and says which directories are the largest.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::ids::TreeId;
use ignite_core::manifest::Family;
use ignite_core::traits::{CommandSpec, Error, Result, RunResult};

use super::{CheckRun, Checks, OpenTree};
use crate::build::{DiskRoom, NativeRoom};
use crate::server::Context;
use crate::trees::{RoomReclaim, TreeBuildControl, Trees, largest_directories};

/// Commands are ended when less than this is free: enough for Ignite's own logs, databases and
/// results while they end.
const STOP_BYTES: u64 = BYTES_PER_GB;
/// No command starts with less than this free once nothing more can be reclaimed. It is the
/// smallest growth a build is ever expected to have.
const START_BYTES: u64 = 2 * BYTES_PER_GB;
/// How long each wait for another command lasts before the space is read again.
const RECHECK: Duration = Duration::from_secs(1);
/// How often a family looks again when a short command keeps the tree from being cleaned: 30
/// seconds in all, as a build in a cloud gate waits.
const CLEANUP_RECHECKS: u32 = 30;
/// How many directories the message names.
const NAMED: usize = 5;

/// The words that start the message of a run that ended for lack of disk space.
pub(super) const DISK_FULL: &str = "disk space ran out";

pub(crate) struct CommandRoom {
    trees: TreeBuildControl,
    probe: Arc<dyn DiskRoom>,
    /// Where a session keeps files of its own, measured beside the checkout for the message.
    home: Option<PathBuf>,
    /// The free space under which the tree is cleaned before a command starts, and what a
    /// compiling family reserves.
    headroom: u64,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    next: u64,
    /// The families whose commands run, by claim, with the bytes each reserved.
    running: BTreeMap<u64, Claim>,
    /// The free space when the running commands were ended for lack of it.
    full: Option<u64>,
    /// Whether a family's run already carries the message about it.
    reported: bool,
    /// The free space when a cleanup last found nothing to delete.
    nothing_to_clean_at: Option<u64>,
}

struct Claim {
    bytes: u64,
    start_free: Option<u64>,
}

impl State {
    /// What the running families are still expected to write while the volume has `free`.
    fn reserved(&self, free: u64) -> u64 {
        self.running
            .values()
            .map(|claim| {
                let written = claim.start_free.map_or(0, |at| at.saturating_sub(free));
                claim.bytes.saturating_sub(written)
            })
            .sum()
    }

    fn compiling(&self) -> bool {
        self.running.values().any(|claim| claim.bytes > 0)
    }
}

/// A family's place among the running commands, given up when it is dropped.
pub(super) struct Admitted {
    room: Arc<CommandRoom>,
    id: u64,
}

impl Drop for Admitted {
    fn drop(&mut self) {
        self.room.lock().running.remove(&self.id);
    }
}

/// What a try at making room came to.
enum Cleanup {
    Freed,
    Nothing,
    /// What uses the tree and kept it from being cleaned.
    Busy(String),
}

impl CommandRoom {
    /// The room on the volume of `trees`' checkout.
    pub(crate) fn new(trees: &Trees) -> CommandRoom {
        CommandRoom {
            trees: trees.build_control(),
            probe: Arc::new(NativeRoom),
            home: std::env::var_os("HOME").map(PathBuf::from),
            headroom: trees.config().checkout_headroom,
            state: Mutex::default(),
        }
    }

    /// A room with the test's own probe and headroom, whose message names only the checkout.
    #[cfg(test)]
    pub(crate) fn with_probe(
        trees: &Trees,
        probe: Arc<dyn DiskRoom>,
        headroom: u64,
    ) -> CommandRoom {
        CommandRoom {
            probe,
            home: None,
            headroom,
            ..CommandRoom::new(trees)
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn claim(self: &Arc<Self>, state: &mut State, bytes: u64, free: Option<u64>) -> Admitted {
        let id = state.next;
        state.next += 1;
        let start_free = free;
        state.running.insert(id, Claim { bytes, start_free });
        Admitted {
            room: self.clone(),
            id,
        }
    }

    /// Makes room for the commands of `family` in `tree`, which compile when `compiles`.
    fn admit(
        self: &Arc<Self>,
        tree: &TreeId,
        family: &str,
        compiles: bool,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Option<Admitted>> {
        let Some((trees, path)) = self
            .trees
            .trees()
            .and_then(|trees| Some((trees.clone(), trees.path(tree)?)))
        else {
            return Ok(None);
        };
        let headroom = self.headroom;
        let growth = if compiles { headroom } else { 0 };
        let mut rechecks = CLEANUP_RECHECKS;
        let mut waiting = None;
        loop {
            if stopped() {
                return Err(Error::Conflict(format!(
                    "stopped waiting for disk space to run {family}"
                )));
            }
            let free = self.probe.available(&path);
            let needed = {
                let mut state = self.lock();
                if state.running.is_empty() {
                    state.full = None;
                    state.reported = false;
                }
                if state.full.is_some() {
                    return Err(Error::Conflict(format!(
                        "{DISK_FULL} before {family} started"
                    )));
                }
                let reserved = free.map_or(0, |free| state.reserved(free));
                let needed = if compiles {
                    growth + reserved
                } else {
                    headroom
                };
                if free.is_none_or(|free| free >= needed) {
                    state.nothing_to_clean_at = None;
                    return Ok(Some(self.claim(&mut state, growth, free)));
                }
                needed
            };
            let free = free.unwrap_or_default();
            let deficit = needed.saturating_add(headroom / 5).saturating_sub(free);
            let cleanup = self.clean(&trees, tree, free, deficit)?;
            if matches!(cleanup, Cleanup::Freed) {
                continue;
            }
            let blocker = {
                let mut state = self.lock();
                match cleanup {
                    _ if compiles && state.compiling() => {
                        "another check that compiles to finish".to_owned()
                    }
                    // A short command, such as `git`, can be all that is in the way.
                    Cleanup::Busy(reason) if (compiles || free < START_BYTES) && rechecks > 0 => {
                        rechecks -= 1;
                        reason
                    }
                    _ if free < START_BYTES => {
                        drop(state);
                        return Err(Error::Conflict(self.message(&trees, tree, free)));
                    }
                    _ => return Ok(Some(self.claim(&mut state, growth, Some(free)))),
                }
            };
            waiting.get_or_insert_with(|| {
                crate::steps::waiting(format!("disk space for {family}: {blocker}"))
            });
            self.probe.pause(RECHECK);
        }
    }

    /// Deletes outputs that no build reads again, then the largest incremental caches, until
    /// `deficit` bytes are gone. Every recorded build stays usable.
    fn clean(&self, trees: &Trees, tree: &TreeId, free: u64, deficit: u64) -> Result<Cleanup> {
        // Measuring the build directories takes seconds, so a fruitless cleanup is not tried
        // again until about as much has been written as a cleanup is worth.
        let fruitless = self
            .lock()
            .nothing_to_clean_at
            .is_some_and(|at| free.saturating_add(BYTES_PER_GB) > at);
        if fruitless {
            return Ok(Cleanup::Nothing);
        }
        let cleaned =
            trees.reclaim_for_room(tree, deficit, &std::collections::BTreeSet::new(), || false)?;
        let nothing = matches!(cleaned, RoomReclaim::Cleaned(0));
        self.lock().nothing_to_clean_at = nothing.then_some(free);
        Ok(match cleaned {
            RoomReclaim::Cleaned(0) => Cleanup::Nothing,
            RoomReclaim::Cleaned(_) => Cleanup::Freed,
            RoomReclaim::Blocked(reason) => Cleanup::Busy(reason),
        })
    }

    /// Whether the running commands must end, or were ended, for lack of space.
    fn must_stop(&self) -> bool {
        let mut state = self.lock();
        if state.full.is_none() {
            state.full = self
                .trees
                .trees()
                .and_then(|trees| self.probe.available(&trees.config().repo))
                .filter(|free| *free < STOP_BYTES);
        }
        state.full.is_some()
    }

    fn message(&self, trees: &Trees, tree: &TreeId, free: u64) -> String {
        let gb = crate::build::gb;
        let roots = trees.path(tree).into_iter().chain(self.home.clone());
        let largest = largest_directories(&roots.collect::<Vec<_>>(), NAMED)
            .into_iter()
            .map(|(bytes, path)| format!("{} ({} GB)", path.display(), gb(bytes)))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{DISK_FULL}: {} GB was free in {tree}, and Ignite ends commands under {} GB and \
             starts none under {} GB. The checks that finished keep their verdicts. The largest \
             directories are {largest}. Delete what you made and no longer need, then run the \
             command again",
            gb(free),
            gb(STOP_BYTES),
            gb(START_BYTES),
        )
    }
}

impl Checks {
    /// Reserves and watches disk space for the commands of every family from now on. Only the
    /// first call counts.
    pub(crate) fn watch_room(&self, room: CommandRoom) {
        let _ = self.command_room.set(Arc::new(room));
    }

    pub(super) fn admit_commands(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        stopped: &dyn Fn() -> bool,
    ) -> Result<Option<Admitted>> {
        let Some(room) = self.command_room.get() else {
            return Ok(None);
        };
        let compiles =
            family.compiles_in_adapter && !ctx.config.checks.compiles_inside(&family.resources);
        room.admit(&tree.id, name, compiles, stopped)
    }

    /// Runs a family's `run` command, ending it when the disk is nearly full.
    pub(super) fn run_watched(&self, ctx: &Context, spec: &CommandSpec) -> RunResult {
        match self.command_room.get() {
            Some(room) => ctx.launcher.run_until(spec, &|| room.must_stop()),
            None => ctx.launcher.run(spec),
        }
    }

    /// Whether `output` is of a command that did not end well while the disk was full. What it
    /// said of its checks then says nothing about the change.
    pub(super) fn ended_by_full_disk(&self, output: &RunResult) -> bool {
        output.exit != Some(0)
            && self
                .command_room
                .get()
                .is_some_and(|room| room.lock().full.is_some())
    }

    /// Adds to `run` that commands were ended for lack of space, with the largest directories,
    /// unless another family that ran at the time has said so.
    pub(super) fn report_full_disk(&self, tree: &OpenTree, run: &mut CheckRun) {
        let Some(room) = self.command_room.get() else {
            return;
        };
        let full = {
            let mut state = room.lock();
            let full = state.full.filter(|_| !state.reported);
            state.reported |= full.is_some();
            full
        };
        if let (Some(free), Some(trees)) = (full, room.trees.trees()) {
            run.incomplete_families
                .push((room.message(&trees, &tree.id, free), tree.path.clone()));
        }
    }
}
