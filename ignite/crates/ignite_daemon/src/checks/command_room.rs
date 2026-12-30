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
//! of their launcher. Near the floor for starting commands, Ignite tries to evict idle targets.
//! If space still drops under [`STOP_BYTES`], it ends the commands while it can still write and
//! saves the verdicts it has.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::config::CloudPool;
use ignite_core::ids::TreeId;
use ignite_core::manifest::Family;
use ignite_core::traits::{CommandSpec, Error, Result, RunResult};

use super::holds::{self, Queued};
use super::{CheckRun, Checks, OpenTree};
use crate::build::{DiskRoom, NativeRoom, outputs_overlap};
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
    reclaimable: BTreeSet<String>,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    next: u64,
    epoch: u64,
    /// The families whose commands run, by claim, with the bytes each reserved.
    running: BTreeMap<u64, Claim>,
    /// Whether the watchdog has tried reclaiming space since it fell below the start floor.
    tried_reclaim: bool,
    /// The free space when the running commands were ended for lack of it.
    full: Option<u64>,
    /// Whether a family's run already carries the message about it.
    reported: bool,
}

struct Claim {
    family: String,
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

    fn needed(&self, growth: u64, headroom: u64, free: Option<u64>) -> u64 {
        let required = if growth == 0 {
            headroom
        } else {
            growth.saturating_add(free.map_or(0, |free| self.reserved(free)))
        };
        required.max(START_BYTES)
    }

    fn compiling_family(&self) -> Option<&str> {
        self.running
            .values()
            .find(|claim| claim.bytes > 0)
            .map(|claim| claim.family.as_str())
    }
}

/// A family's place among the running commands, given up when it is dropped.
pub(super) struct Admitted {
    room: Arc<CommandRoom>,
    id: u64,
}

impl Drop for Admitted {
    fn drop(&mut self) {
        let mut state = self.room.lock();
        state.running.remove(&self.id);
        state.epoch += 1;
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
    pub(crate) fn new(trees: &Trees, cloud: Option<&CloudPool>) -> CommandRoom {
        CommandRoom {
            trees: trees.build_control(),
            probe: Arc::new(NativeRoom),
            home: std::env::var_os("HOME").map(PathBuf::from),
            headroom: trees.config().checkout_headroom,
            reclaimable: cloud
                .into_iter()
                .flat_map(|pool| pool.reclaim.values())
                .flatten()
                .cloned()
                .collect(),
            state: Mutex::default(),
        }
    }

    /// A room with the test's own probe and headroom, whose message names only the checkout.
    #[cfg(test)]
    pub(crate) fn with_probe(
        trees: &Trees,
        probe: Arc<dyn DiskRoom>,
        headroom: u64,
        reclaimable: BTreeSet<String>,
    ) -> CommandRoom {
        CommandRoom {
            probe,
            home: None,
            headroom,
            reclaimable,
            ..CommandRoom::new(trees, None)
        }
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn claim(
        self: &Arc<Self>,
        state: &mut State,
        family: &str,
        bytes: u64,
        mut start_free: Option<u64>,
    ) -> Admitted {
        if bytes > 0 && state.compiling_family().is_some() {
            // Overlapping claims see the same writes. After one of them exits, the space
            // it used is still gone and must not count as writes by the surviving claim.
            start_free = None;
            for peer in state.running.values_mut() {
                peer.start_free = None;
            }
        }
        let id = state.next;
        state.next += 1;
        state.epoch += 1;
        state.running.insert(
            id,
            Claim {
                family: family.to_owned(),
                bytes,
                start_free,
            },
        );
        Admitted {
            room: self.clone(),
            id,
        }
    }

    /// Makes room for the commands of `family` in `tree`, which compile when `compiles`.
    pub(super) fn admit(
        self: &Arc<Self>,
        tree: &TreeId,
        family: &str,
        compiles: bool,
        required_outputs: &[&str],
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
        let mut linked = (0, BTreeSet::new());
        let mut waiting: Option<crate::steps::Waiting> = None;
        loop {
            if stopped() {
                return Err(Error::Conflict(format!(
                    "stopped waiting for disk space to run {family}"
                )));
            }
            let epoch = self.lock().epoch;
            let free = self.probe.available(&path);
            if let Some(free) = free {
                trees.saw_free(tree, free);
            }
            let (needed, peer) = {
                let mut state = self.lock();
                // A reading made before a claim changed can miss the departing family's last
                // writes or cleanup. Take a fresh reading before making another decision.
                if state.epoch != epoch {
                    continue;
                }
                if state.running.is_empty() {
                    state.full = None;
                    state.reported = false;
                    state.tried_reclaim = false;
                }
                if state.full.is_some() {
                    return Err(Error::Conflict(format!(
                        "{DISK_FULL} before {family} started"
                    )));
                }
                let needed = state.needed(growth, headroom, free);
                if free.is_none_or(|free| free >= needed) {
                    return Ok(Some(self.claim(&mut state, family, growth, free)));
                }
                let peer = state
                    .compiling_family()
                    .filter(|_| compiles)
                    .map(|peer| format!("the {peer} check to finish"));
                (needed, peer)
            };
            let free = free.unwrap_or_default();
            if free < START_BYTES {
                // A command that ends, or builds, can remove the other links to an output.
                if linked.0 != epoch {
                    linked = (epoch, BTreeSet::new());
                }
                let short = (free, &mut linked.1);
                if self.reclaim_idle(&trees, tree, &path, family, required_outputs, short) > free {
                    continue;
                }
            }
            let blocker = if let Some(peer) = peer.as_ref().filter(|_| free >= START_BYTES) {
                // A compiling check holds the tree against incremental cleanup. Recheck
                // admission as its reservation changes before asking to clean the tree.
                peer.clone()
            } else {
                let deficit = needed.saturating_add(headroom / 5).saturating_sub(free);
                let cleanup = Self::clean(&trees, tree, free, deficit)?;
                if matches!(cleanup, Cleanup::Freed) {
                    continue;
                }
                let free = self.probe.available(&path).unwrap_or(free);
                let mut state = self.lock();
                if state.epoch != epoch || state.full.is_some() {
                    continue;
                }
                if free >= state.needed(growth, headroom, Some(free)) {
                    return Ok(Some(self.claim(&mut state, family, growth, Some(free))));
                }
                match (peer, cleanup) {
                    (Some(peer), _) => peer,
                    // A short command, such as `git`, can be all that is in the way.
                    (None, Cleanup::Busy(reason))
                        if (compiles || free < START_BYTES) && rechecks > 0 =>
                    {
                        rechecks -= 1;
                        reason
                    }
                    _ if free < START_BYTES => {
                        drop(state);
                        return Err(Error::Conflict(self.message(&trees, tree, free)));
                    }
                    _ => return Ok(Some(self.claim(&mut state, family, growth, Some(free)))),
                }
            };
            let reason = format!("disk space for {family}: {blocker}");
            if let Some(waiting) = &mut waiting {
                waiting.update(&reason, None, None);
            } else {
                waiting = Some(crate::steps::waiting(reason));
            }
            self.probe.pause(RECHECK);
        }
    }

    /// Deletes outputs that no build reads again, then the largest incremental caches, until
    /// `deficit` bytes are gone. Every recorded build stays usable. A cleanup that found nothing
    /// more to delete is not tried again on the same short disk ([`Trees::reclaim_for_room`]).
    fn clean(trees: &Trees, tree: &TreeId, free: u64, deficit: u64) -> Result<Cleanup> {
        let none = BTreeSet::new();
        let cleaned = trees.reclaim_for_room(tree, (free, deficit), &none, || false)?;
        Ok(match cleaned {
            RoomReclaim::Cleaned(0) => Cleanup::Nothing,
            RoomReclaim::Cleaned(_) => Cleanup::Freed,
            RoomReclaim::Blocked(reason) => Cleanup::Busy(reason),
        })
    }

    /// Tries the configured rebuildable caches while the disk is critically short. Output
    /// locks protect running work, and an arriving check may name outputs it has yet to lock.
    ///
    /// `linked` holds the outputs found to be hard links to files that stay, which this leaves.
    ///
    /// `free` is the caller's reading of the volume. It is read again only while outside caches
    /// are measured and after a deletion, and the latest reading is returned.
    fn reclaim_idle(
        &self,
        trees: &Trees,
        tree: &TreeId,
        path: &Path,
        family: &str,
        required_outputs: &[&str],
        (free, linked): (u64, &mut BTreeSet<String>),
    ) -> u64 {
        let latest = Cell::new(free);
        let read = || {
            if let Some(free) = self.probe.available(path) {
                latest.set(free);
            }
        };
        let short = || {
            read();
            latest.get() < START_BYTES
        };
        match trees.reclaim_outside_cache(tree, Some(family), &short) {
            Ok(cleanup) if cleanup.reclaimed == 0 => {}
            Ok(_) => read(),
            Err(error) => {
                eprintln!("ignite: could not reclaim outside caches in {tree}: {error}");
                read();
            }
        }
        let compiled = trees.config().compiled_outputs.get();
        for output in self.reclaimable.iter().filter(|output| {
            compiled.contains(*output)
                && !required_outputs
                    .iter()
                    .any(|required| outputs_overlap(output, required))
        }) {
            if latest.get() >= START_BYTES {
                break;
            }
            // An output that is absent, in use or only links leaves the last reading as it was.
            match trees.discard_unlinked(tree, output, linked) {
                Ok(0) => {}
                Ok(_) => read(),
                Err(error) => {
                    eprintln!("ignite: could not discard {output} in {tree}: {error}");
                    read();
                }
            }
        }
        latest.get()
    }

    /// Whether the running commands must end, or were ended, for lack of space.
    fn must_stop(&self, tree: Option<&TreeId>, family: &str) -> bool {
        let mut state = self.lock();
        if state.full.is_some() {
            return true;
        }
        let (Some(trees), Some(tree)) = (self.trees.trees(), tree) else {
            return false;
        };
        let path = &trees.config().repo;
        let Some(mut free) = self.probe.available(path) else {
            return false;
        };
        if free >= START_BYTES {
            state.tried_reclaim = false;
        } else if free < STOP_BYTES || !state.tried_reclaim {
            // Retry on the way down to the stop floor. A busy target from the earlier attempt
            // may have become idle, or the check may have filled the disk between polls.
            state.tried_reclaim = true;
            self.reclaim_idle(
                &trees,
                tree,
                path,
                family,
                &[],
                (free, &mut BTreeSet::new()),
            );
            // Ending a check is final, so this reads the volume once more.
            free = self.probe.available(path).unwrap_or(free);
            state.full = (free < STOP_BYTES).then_some(free);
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
        let required_outputs: Vec<_> = family
            .needs
            .iter()
            .filter_map(|name| self.settings.manifest.products.get(name))
            .flat_map(|product| product.outputs.iter().map(String::as_str))
            .collect();
        room.admit(&tree.id, name, compiles, &required_outputs, stopped)
    }

    /// Runs a family's `run` command, ending it when the disk is nearly full. Once a test
    /// process has ended, Cargo has too, and builds may add to the crates of `queued`. They may
    /// do so too while the command waits for cores. A command that compiles in its adapter gives
    /// back each output that it says it has finished with ([`holds::DONE_ENV`]).
    pub(super) fn run_watched(
        &self,
        ctx: &Context,
        spec: &CommandSpec,
        family: &str,
        queued: Option<&Queued<'_>>,
    ) -> RunResult {
        let room = self.command_room.get();
        let gives_back = queued.map(|queued| queued.hold).zip(
            (spec.env.iter())
                .find(|(name, _)| name == holds::DONE_ENV)
                .map(|(_, file)| Path::new(file)),
        );
        let queued = queued.filter(|queued| holds::holds_crates(queued.hold));
        let narrows = queued
            .map(|queued| queued.hold)
            .zip(super::units::env_units_file(&spec.env));
        if room.is_none() && queued.is_none() && gives_back.is_none() {
            return ctx.launcher.run(spec);
        }
        let cancelled = || {
            if let Some((hold, units)) = &narrows
                && holds::holds_crates(hold)
                && super::units::ran_a_test(units)
            {
                holds::tests_started(hold);
            }
            if let Some((hold, done)) = gives_back {
                holds::give_back(hold, done);
            }
            room.is_some_and(|room| room.must_stop(spec.tree.as_ref(), family))
        };
        match queued {
            Some(queued) => (ctx.launcher).run_until_yielding(spec, queued, &cancelled),
            None => ctx.launcher.run_until(spec, &cancelled),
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
