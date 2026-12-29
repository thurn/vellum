//! Waiting for a build slot and for free space on the volume holding the trees.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{File, TryLockError};
use std::path::Path;
#[cfg(test)]
use std::sync::Arc;
use std::time::Duration;

use ignite_core::capacity::BYTES_PER_GB;
use ignite_core::fleet::DEFAULT_TREE_CEILING_GB;
use ignite_core::ids::TreeId;
use ignite_core::protocol::host::ExpressBuildStage;
use ignite_core::traits::{BuildResult, Error, Result};

use super::flight::{FlightGuard, STOP_RECHECK};
use super::growth::{Estimate, FlightKey, gb};
use super::{BuildManager, NOT_STARTED, Plan};
use crate::trees::{
    BuildSlot, CommandOwner, SharedCommandLock, Trees, ceiling_bytes, command_lock, volume_space,
};

mod cleanup;
mod defer;
use cleanup::Cleanup;
pub(crate) use defer::{Refusal, awaits_reader, deferred_wait};

const DISK_WAIT: &str = "disk space:";
pub(super) const RECHECK: Duration = Duration::from_secs(10);

/// The available bytes on the tree volume and a way to wait.
pub trait DiskRoom: Send + Sync {
    fn available(&self, root: &Path) -> Option<u64>;
    fn pause(&self, how_long: Duration);
}

/// A build slot and the shared tree lock that excludes cleanup until the result is recorded.
pub(super) struct PreparedBuild {
    _slot: BuildSlot,
    _command_lock: SharedCommandLock,
}

/// What came of asking for a build's slot and room.
enum Space {
    /// The build may start. A product that compiles nothing holds no slot.
    Ready(Option<PreparedBuild>),
    /// Another build made the product meanwhile.
    Made,
}

pub(crate) struct NativeRoom;

impl DiskRoom for NativeRoom {
    fn available(&self, root: &Path) -> Option<u64> {
        volume_space(root).map(|disk| disk.available)
    }

    fn pause(&self, how_long: Duration) {
        std::thread::sleep(how_long);
    }
}

impl BuildManager {
    /// Separate build outputs that a cloud checkout may discard under disk pressure.
    pub(crate) fn with_room_outputs(mut self, outputs: BTreeMap<String, Vec<String>>) -> Self {
        self.room_outputs = outputs;
        self
    }

    /// Outputs that a product's build in a cloud checkout deletes before incremental caches.
    pub(crate) fn with_discard_first(mut self, outputs: BTreeMap<String, Vec<String>>) -> Self {
        self.discard_first = outputs;
        self
    }

    /// A room probe for tests. The live manager reads the tree root from the fleet notice.
    #[cfg(test)]
    #[must_use]
    pub fn with_room(mut self, room: Arc<dyn DiskRoom>) -> Self {
        self.room = Some(room);
        self
    }

    /// Puts a build of another tree in flight for tests, standing for a build whose end or
    /// cleanup could free space, so that a build on a short disk waits.
    #[cfg(test)]
    pub(crate) fn hold_other_build(&self) {
        let request = super::Request {
            tree: TreeId::new("tree-held").unwrap(),
            product: "held".to_owned(),
            packages: Vec::new(),
        };
        let hash = ignite_core::ids::InputHash::new("e".repeat(64)).unwrap();
        super::lock(&self.state).flights.insert(
            (request, hash),
            Arc::new(super::flight::Flight::new(Vec::new(), None, None)),
        );
    }

    /// Reserves `bytes` at `start_free` for the build put in flight by [`Self::hold_other_build`].
    #[cfg(test)]
    pub(crate) fn reserve_other_build(&self, bytes: u64, start_free: u64) {
        let mut state = super::lock(&self.state);
        let key = state
            .flights
            .keys()
            .find(|(request, _)| request.product == "held")
            .expect("hold_other_build must be called first")
            .clone();
        state.reserve(
            &key,
            Estimate {
                bytes,
                measured: Some(bytes),
            },
            std::path::PathBuf::new(),
            Some(start_free),
            true,
        );
    }

    /// Ends the build that [`Self::hold_other_build`] put in flight.
    #[cfg(test)]
    pub(crate) fn end_other_build(&self) {
        let mut state = super::lock(&self.state);
        state
            .flights
            .retain(|(request, _), _| request.product != "held");
        state.room_epoch = state.room_epoch.wrapping_add(1);
    }

    /// Records measured cold builds of `product` that added `bytes` each, for tests.
    #[cfg(test)]
    pub(crate) fn seed_growth(&self, product: &str, bytes: &[u64]) {
        let samples = bytes
            .iter()
            .map(|&bytes| super::growth::Sample { bytes, cold: true });
        super::lock(&self.state)
            .growth
            .entry(product.to_owned())
            .or_default()
            .extend(samples);
    }

    /// The bytes each recorded measurement of `product` says its build added, for tests.
    #[cfg(test)]
    pub(crate) fn growth_of(&self, product: &str) -> Vec<u64> {
        super::lock(&self.state)
            .growth
            .get(product)
            .map_or_default(|samples| samples.iter().map(|sample| sample.bytes).collect())
    }

    /// How many builds in flight wait for room, for tests.
    #[cfg(test)]
    pub(crate) fn waiting_for_room(&self) -> usize {
        super::lock(&self.state).waiting_for_room.len()
    }

    /// The bytes all admitted builds hold in reserve, for tests.
    #[cfg(test)]
    pub(crate) fn reserved_bytes(&self) -> u64 {
        super::lock(&self.state).reserved_by_others(None, u64::MAX)
    }

    pub(super) fn stopped_waiting(&self, plan: &Plan, blocker: Option<&str>) -> BuildResult {
        let blocker = blocker.map_or_else(String::new, |blocker| {
            format!(" after waiting for {blocker}")
        });
        self.failure(
            &plan.request.product,
            &format!(
                "{NOT_STARTED}stopped waiting to build {} in {}{blocker}: its work was asked to stop or has ended",
                plan.request.product, plan.request.tree
            ),
        )
    }

    pub(super) fn tracks_compiled_outputs(&self, plan: &Plan) -> bool {
        plan.product.uses_build_slot()
            || self
                .tree_control
                .get()
                .and_then(crate::trees::TreeBuildControl::trees)
                .is_some_and(|trees| {
                    plan.product
                        .outputs
                        .iter()
                        .any(|dir| trees.is_compiled_output(Path::new(dir)))
                })
    }

    /// Disk and slot waits happen before the launcher asks for cores.
    pub(super) fn prepare_space(
        &self,
        plan: &Plan,
        flight: &FlightGuard<'_>,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<Option<PreparedBuild>, BuildResult> {
        self.admitted(plan, self.try_space(plan, flight, stopped))
    }

    /// The answer to a build whose [`Self::try_space`] ended with `result`.
    fn admitted(
        &self,
        plan: &Plan,
        result: std::result::Result<Space, Refusal>,
    ) -> std::result::Result<Option<PreparedBuild>, BuildResult> {
        match result {
            Ok(Space::Ready(prepared)) => Ok(prepared),
            Ok(Space::Made) => Err(BuildResult::Current),
            Err(refusal) => {
                let error = Error::from(refusal);
                Err(self.failure(&plan.request.product, &format!("{NOT_STARTED}{error}")))
            }
        }
    }

    /// Takes the slot and room that a build needs.
    fn try_space(
        &self,
        plan: &Plan,
        flight: &FlightGuard<'_>,
        stopped: &dyn Fn() -> bool,
    ) -> std::result::Result<Space, Refusal> {
        let trees = self
            .tree_control
            .get()
            .and_then(crate::trees::TreeBuildControl::trees);
        let key = flight.key();
        let made = || self.made_while_waiting(plan, flight);
        // `made` answers yes only once, so the wait that asked passes the answer on.
        match trees.as_ref() {
            Some(trees) if self.tracks_compiled_outputs(plan) => self
                .prepare_compiled(
                    trees,
                    &plan.request.tree,
                    &plan.product.outputs,
                    Some(flight.command_owner()),
                    Some(&key),
                    (stopped, &made),
                )
                .map(|prepared| {
                    prepared.map_or(Space::Made, |prepared| Space::Ready(Some(prepared)))
                }),
            _ if self.room.is_some() => self
                .wait_for_room(
                    None,
                    &plan.request.tree,
                    Some(&key),
                    || {
                        (
                            plan.path.clone(),
                            u64::from(DEFAULT_TREE_CEILING_GB) * BYTES_PER_GB / 2,
                        )
                    },
                    (stopped, &made),
                )
                .map(|admitted| {
                    if admitted {
                        Space::Ready(None)
                    } else {
                        Space::Made
                    }
                }),
            _ => Ok(Space::Ready(None)),
        }
    }

    /// Whether another build made the product of `plan` while its flight stood aside, so that
    /// it needs no build slot, cleanup or room any more. A flight that holds its outputs
    /// answers no: no other build can have written them.
    fn made_while_waiting(&self, plan: &Plan, flight: &FlightGuard<'_>) -> bool {
        flight.flight.stands_aside() && self.made_while_aside(plan, flight)
    }

    fn prepare_compiled(
        &self,
        trees: &Trees,
        tree: &TreeId,
        outputs: &[String],
        owner: Option<CommandOwner>,
        own: Option<&FlightKey>,
        (stopped, made): (&dyn Fn() -> bool, &dyn Fn() -> bool),
    ) -> std::result::Result<Option<PreparedBuild>, Refusal> {
        let product = own.map_or("the express build", |(request, _)| request.product.as_str());
        let Some(slot) = Self::wait_for_slot(trees, tree, outputs, product, (stopped, made))?
        else {
            return Ok(None);
        };
        let (_, settings) = trees.build_volume();
        self.discard_unneeded(trees, tree, outputs, own);
        let path = trees
            .path(tree)
            .ok_or_else(|| Error::NotFound(format!("build tree {tree}")))?;
        let growth = self.measured_growth(own);
        self.reclaim_before_prepare(trees, tree, &path, outputs, own, growth);
        trees.prepare_build(
            tree,
            ceiling_bytes(&settings),
            growth,
            self.probe(),
            stopped,
        )?;
        let admitted = self.wait_for_room(
            Some((trees, outputs)),
            tree,
            own,
            || {
                let (_, settings) = trees.build_volume();
                (path.clone(), ceiling_bytes(&settings) / 2)
            },
            (stopped, made),
        )?;
        if !admitted {
            return Ok(None);
        }
        let lock = shared_build_lock(&path, tree, stopped)?;
        Ok(Some(PreparedBuild {
            _slot: slot,
            _command_lock: trees.hold_command_lock(&path, lock, owner),
        }))
    }

    fn wait_for_slot(
        trees: &Trees,
        tree: &TreeId,
        outputs: &[String],
        product: &str,
        (stopped, made): (&dyn Fn() -> bool, &dyn Fn() -> bool),
    ) -> Result<Option<BuildSlot>> {
        let mut waiting = None;
        while !stopped() {
            // Asked before the slot: taking one can clear another tree's builds.
            if made() {
                return Ok(None);
            }
            if let Some(slot) = trees.take_build_slot(tree, outputs, true)? {
                return Ok(Some(slot));
            }
            waiting.get_or_insert_with(|| {
                crate::steps::waiting(format!("a build slot for {tree} before building {product}"))
            });
            std::thread::sleep(STOP_RECHECK);
        }
        Err(Error::Conflict(format!(
            "stopped waiting for a build slot in {tree}"
        )))
    }

    pub(super) fn express_space(
        &self,
        path: &Path,
        output: &Path,
        stage: ExpressBuildStage,
    ) -> Result<()> {
        let Some(trees) = self
            .tree_control
            .get()
            .and_then(crate::trees::TreeBuildControl::trees)
        else {
            return Ok(());
        };
        let Some(tree) = trees.tree_at(path) else {
            return Ok(());
        };
        if trees.path(&tree).as_deref() != Some(path) || !trees.is_compiled_output(output) {
            return Ok(());
        }
        match stage {
            ExpressBuildStage::Prepare => {
                let activity = crate::steps::current();
                let cancelled = || {
                    activity
                        .as_ref()
                        .is_some_and(|activity| activity.cancelled())
                };
                let waits: (&dyn Fn() -> bool, &dyn Fn() -> bool) = (&cancelled, &|| false);
                let _slot = self.prepare_compiled(&trees, &tree, &[], None, None, waits)?;
                if cancelled() {
                    return Err(Error::Conflict(format!(
                        "the express build in {tree} was stopped"
                    )));
                }
                // The runner is in the verb process. An output directory keeps its slot
                // between this reply and the runner starting Cargo.
                Trees::create_build_output(&tree, path, output)?;
            }
            ExpressBuildStage::Passed => {
                trees.measure_build(&tree, Some(path.join(output).join("express.log")));
            }
            ExpressBuildStage::Failed => trees.measure_build(&tree, None),
        }
        Ok(())
    }

    /// The probe of the tree volume's free space.
    pub(super) fn probe(&self) -> &dyn DiskRoom {
        self.room.as_deref().unwrap_or(&NativeRoom)
    }

    /// Waits until the tree volume has room for the build, so that it does not start and then
    /// fail with `ENOSPC` partway through, and reserves that room until its flight ends.
    ///
    /// The build needs its estimate (see `growth`) free beyond what the other admitted builds
    /// are still expected to write; `volume` gives the volume's root and the fallback estimate,
    /// half the tree ceiling, which a build over its own existing outputs halves
    /// (`growth::WARM_FALLBACK_SHARE`). Room comes back only when another build ends or cleans its tree,
    /// so the build waits only while some other build is running and not itself waiting for
    /// room. Two builds that wait for room therefore never wait for each other. After cleaning
    /// its own tree, a fleet build can clear idle ticket trees one at a time. With no more
    /// space to recover, a build starts at once. In a cloud container the one tree's outputs
    /// sit under the ceiling and nothing else builds, so waiting there would never end. The one
    /// exception is a build whose measured growth alone exceeds the free space after cleanup.
    /// A cloud checkout can also discard configured outputs to make room for that build. The
    /// admission decision always uses a fresh reading from the checkout's volume.
    ///
    /// `own` is the waiting build's flight, `None` for an express build, which runs in the verb's
    /// process and so reserves nothing.
    ///
    /// Returns false, reserving and cleaning nothing more, once `made` says that another build
    /// made the product.
    fn wait_for_room(
        &self,
        cleanup: Option<(&Trees, &[String])>,
        tree: &TreeId,
        own: Option<&FlightKey>,
        volume: impl Fn() -> (std::path::PathBuf, u64),
        (stopped, made): (&dyn Fn() -> bool, &dyn Fn() -> bool),
    ) -> std::result::Result<bool, Refusal> {
        let probe = self.probe();
        let product = own.map_or("the express build", |(request, _)| request.product.as_str());
        let (present, most) = self.build_basis(own);
        let (cold, warm) = (present == Some(false), present == Some(true));
        // Read once: the outputs do not change while their build waits.
        let held = self.held_for_fallback(own.filter(|_| warm));
        let mut waiting: Option<crate::steps::Waiting> = None;
        let mut cleaned = Cleanup::new(self.cleanup_retries(product, cleanup.map(|(t, _)| t)));
        let mut reclaimed_beside = false;
        let result = loop {
            if stopped() {
                break Err(Refusal::Failed(Error::Conflict(format!(
                    "stopped waiting for disk space to build in {tree}"
                ))));
            }
            let epoch = super::lock(&self.state).room_epoch;
            if made() {
                break Ok(false);
            }
            let (root, fallback) = volume();
            let free = probe.available(&root);
            crate::steps::waited::observe_free_bytes(free);
            if let (Some((trees, _)), Some(free)) = (cleanup, free) {
                trees.saw_free(tree, free);
            }
            let mut state = super::lock(&self.state);
            // A peer can write or release space before it gives up its reservation. Do not
            // admit a build or start reclaiming with a reading from before that change.
            if state.room_epoch != epoch {
                continue;
            }
            let estimate = Self::estimate(&state, own, present, held, (fallback, most));
            let admit = |state: &mut super::State| {
                if let Some(own) = own {
                    state.reserve(own, estimate, root.clone(), free, cold);
                }
            };
            let Some(free) = free else {
                admit(&mut state);
                break Ok(true);
            };
            let reserved = state.reserved_by_others(own, free);
            let needed = estimate.bytes.saturating_add(reserved);
            if free >= needed {
                admit(&mut state);
                break Ok(true);
            }
            if !state.others_running(own) {
                match self.handle_short_alone(
                    cleanup,
                    &mut cleaned,
                    (
                        tree, product, own, &root, free, reserved, needed, estimate, warm, cold,
                    ),
                    state,
                    stopped,
                ) {
                    ShortOutcome::Retry => continue,
                    ShortOutcome::Admit => break Ok(true),
                    ShortOutcome::Fail(err) => break Err(err),
                }
            }
            if !reclaimed_beside
                && let Some((trees, requested)) = cleanup
                && trees.config().checkout_only
                && trees.config().checkout_headroom > 0
            {
                reclaimed_beside = true;
                drop(state);
                let reclaimed = self.reclaim_beside_running(
                    (trees, requested),
                    tree,
                    &root,
                    own,
                    (needed - free, estimate.bytes),
                    stopped,
                );
                state = super::lock(&self.state);
                if reclaimed > 0 || state.room_epoch != epoch {
                    continue;
                }
            }
            self.wait_for_peer_room(
                state,
                &mut waiting,
                (tree, product, own),
                (free, reserved, estimate, warm),
                stopped,
            );
        };
        if result.is_err()
            && let Some(own) = own
        {
            super::lock(&self.state).waiting_for_room.remove(own);
        }
        result
    }

    fn wait_for_peer_room(
        &self,
        mut state: std::sync::MutexGuard<'_, super::State>,
        waiting: &mut Option<crate::steps::Waiting>,
        (tree, product, own): (&TreeId, &str, Option<&FlightKey>),
        (free, reserved, estimate, warm): (u64, u64, Estimate, bool),
        stopped: &dyn Fn() -> bool,
    ) {
        if let Some(own) = own
            && state.waiting_for_room.insert(own.clone())
        {
            state.room_epoch = state.room_epoch.wrapping_add(1);
        }
        let epoch = state.room_epoch;
        let peers = state
            .flights
            .keys()
            .filter(|key| Some(*key) != own && !state.waiting_for_room.contains(*key))
            .map(|(request, _)| request.product.clone())
            .collect::<BTreeSet<_>>();
        drop(state);
        let peers = peers.into_iter().collect::<Vec<_>>().join(", ");
        update_disk_wait(
            waiting,
            tree,
            product,
            (free, reserved),
            estimate,
            warm,
            &peers,
        );
        pause_for_room(self.probe(), stopped, &|| {
            super::lock(&self.state).room_epoch != epoch
        });
    }

    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn handle_short_alone(
        &self,
        cleanup: Option<(&Trees, &[String])>,
        cleaned: &mut Cleanup,
        ctx: (
            &TreeId,
            &str,
            Option<&FlightKey>,
            &Path,
            u64,
            u64,
            u64,
            Estimate,
            bool,
            bool,
        ),
        mut state: std::sync::MutexGuard<'_, super::State>,
        stopped: &dyn Fn() -> bool,
    ) -> ShortOutcome {
        let (tree, product, own, root, free, reserved, needed, estimate, warm, cold) = ctx;
        let probe = self.probe();
        if cleaned.attempt.is_none()
            && let Some((trees, requested)) = cleanup
        {
            drop(state);
            let may_discard = || {
                !stopped()
                    && estimate.measured.is_some_and(|measured| {
                        probe.available(root).is_some_and(|free| free < measured)
                    })
            };
            let short = (free, needed - free);
            cleaned.attempt = Some(self.reclaim((trees, requested), tree, own, short, may_discard));
            return ShortOutcome::Retry;
        }
        if let Some((trees, _)) = cleanup
            && cleaned.idle.can_clear(trees)
        {
            drop(state);
            cleaned.idle.clear_one(trees, tree, root);
            return ShortOutcome::Retry;
        }
        if let Some(measured) = estimate.measured.filter(|measured| free < *measured) {
            drop(state);
            if let Some(reason) = cleaned.retry(tree) {
                let _waiting = crate::steps::waiting(reason);
                pause_for_room(probe, stopped, &|| false);
                return ShortOutcome::Retry;
            }
            return ShortOutcome::Fail(cleaned.shortfall(
                tree,
                product,
                root,
                (free, reserved),
                (estimate.bytes, measured),
            ));
        }
        report_short_build(tree, product, free, estimate, warm);
        if let Some(own) = own {
            state.reserve(own, estimate, root.to_path_buf(), Some(free), cold);
        }
        ShortOutcome::Admit
    }
}

fn report_short_build(tree: &TreeId, product: &str, free: u64, estimate: Estimate, warm: bool) {
    let source = estimate_source(estimate, product, warm);
    eprintln!(
        "ignite: {tree} builds {product} with {} GB free, under the {} GB it may \
                     need ({source}), because no other build on this machine could free space",
        gb(free),
        gb(estimate.bytes),
    );
}

pub(super) fn pause_for_room(
    probe: &dyn DiskRoom,
    stopped: &dyn Fn() -> bool,
    changed: &dyn Fn() -> bool,
) {
    let mut paused = Duration::ZERO;
    while paused < RECHECK && !stopped() && !changed() {
        probe.pause(STOP_RECHECK);
        paused += STOP_RECHECK;
    }
}

enum ShortOutcome {
    Retry,
    Admit,
    Fail(Refusal),
}

fn estimate_source(estimate: Estimate, product: &str, warm: bool) -> String {
    estimate.measured.map_or_else(
        || {
            if warm {
                "by the size of the outputs already present".to_owned()
            } else {
                "for a build from nothing".to_owned()
            }
        },
        |_| format!("what {product} has recently needed"),
    )
}

/// Names why admission blocked, so a reservation by running builds is distinguishable from a
/// genuine free-space shortage below this build's own estimate.
pub(super) fn limiting_cause(free: u64, estimate_bytes: u64, reserved: u64) -> &'static str {
    match (free < estimate_bytes, reserved > 0) {
        (true, true) => "free-space-and-reservation",
        (false, true) => "reserved-by-running-builds",
        (true | false, false) => "free-space-shortage",
    }
}

fn update_disk_wait(
    waiting: &mut Option<crate::steps::Waiting>,
    tree: &TreeId,
    product: &str,
    space: (u64, u64),
    estimate: Estimate,
    warm: bool,
    peers: &str,
) {
    let reason = disk_wait_reason(product, space, estimate, warm, peers);
    if let Some(current) = waiting {
        current.update(&reason, None, None);
    } else {
        let (free, reserved) = space;
        crate::steps::waited::disk_admission(
            product,
            free,
            estimate.bytes,
            reserved,
            estimate.measured,
        );
        eprintln!("ignite: {tree} waits to build: {reason}");
        *waiting = Some(crate::steps::waiting(reason));
    }
}

fn disk_wait_reason(
    product: &str,
    (free, reserved): (u64, u64),
    estimate: Estimate,
    warm: bool,
    peers: &str,
) -> String {
    let source = estimate_source(estimate, product, warm);
    let cause = limiting_cause(free, estimate.bytes, reserved);
    format!(
        "{DISK_WAIT} {cause}; {} GB free, under the {} GB {product} may need ({source}) \
         plus {} GB that running builds may still write (waiting for {peers})",
        gb(free),
        gb(estimate.bytes),
        gb(reserved),
    )
}

/// Keeps a build's outputs in place through publication of its result. Supervisors
/// also hold this lock while running, so cleanup is excluded across daemon restarts.
fn shared_build_lock(path: &Path, tree: &TreeId, stopped: &dyn Fn() -> bool) -> Result<File> {
    let command_lock = command_lock(path)?;
    let mut waiting = None;
    while !stopped() {
        match command_lock.try_lock_shared() {
            Ok(()) => return Ok(command_lock),
            Err(TryLockError::WouldBlock) => {
                waiting.get_or_insert_with(|| {
                    crate::steps::waiting(format!("the shared tree command lock in {tree}"))
                });
                std::thread::sleep(STOP_RECHECK);
            }
            Err(TryLockError::Error(error)) => return Err(error.into()),
        }
    }
    Err(Error::Conflict(format!(
        "stopped waiting for the shared tree command lock in {tree}"
    )))
}
