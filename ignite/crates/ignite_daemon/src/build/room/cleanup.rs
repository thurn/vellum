//! Making room for a build on a short disk, and saying why there is still too little.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use ignite_core::ids::TreeId;
use ignite_core::protocol::cloud::is_cloud_gate;
use ignite_core::protocol::hub::{DiskAdmission, DiskObservation};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Error, Result};

use super::super::growth::{FlightKey, gb};
use super::super::{BuildManager, DISK_ADMISSION_PREFIX, lock};
use super::Refusal;
use crate::trees::{OutsideCleanup, RoomReclaim, Trees, ceiling_bytes, room_candidate_bytes};

/// A mixed cloud gate can be running a check as a different family asks to build. Give that
/// check time to drop its shared lock, while bounding the wait for a persistent tree occupant.
const CLEANUP_RECHECKS: u8 = 3;
/// Cloned outputs can share most of their blocks. Bound how many warm trees a single
/// build can clear even if the deletions return almost no space.
const MAX_IDLE_CLEARS: usize = 3;

/// What one build's wait for room has cleaned so far.
pub(super) struct Cleanup {
    pub(super) attempt: Option<CleanupAttempt>,
    pub(super) idle: IdleCleanup,
    retries: u8,
    /// Whether the build waits for readers of the checkout at all.
    waits: bool,
    /// The bytes that attempts before `attempt` freed, so a refusal reports all of them.
    earlier: u64,
}

impl Cleanup {
    pub(super) fn new(retries: u8) -> Self {
        Self {
            attempt: None,
            idle: IdleCleanup::default(),
            retries,
            waits: retries > 0,
            earlier: 0,
        }
    }

    /// What keeps the last attempt from finishing, when another attempt may follow it. The
    /// caller waits for that before it tries again.
    pub(super) fn retry(&mut self, tree: &TreeId) -> Option<String> {
        let attempt = self.attempt.as_ref()?;
        let blocker = attempt.blocker(tree)?;
        self.retries = self.retries.checked_sub(1)?;
        self.earlier = self.earlier.saturating_add(attempt.reclaimed());
        self.attempt = None;
        Some(blocker)
    }

    pub(super) fn shortfall(
        &mut self,
        tree: &TreeId,
        product: &str,
        volume: &Path,
        (free, reserved): (u64, u64),
        growth: (u64, u64),
    ) -> Refusal {
        let busy = self.waits && matches!(&self.attempt, Some(attempt) if attempt.has_reader());
        let cleanup = self.attempt.take().map(|attempt| (attempt, self.earlier));
        let (error, shortage) = shortfall(tree, product, volume, free, reserved, growth, cleanup);
        if busy {
            let shortage = Some(Box::new(shortage));
            return Refusal::Busy { error, shortage };
        }
        crate::steps::waited::disk_refusal(shortage);
        Refusal::Failed(error)
    }
}

#[derive(Default)]
pub(super) struct IdleCleanup {
    cleared: BTreeSet<String>,
    exhausted: bool,
}

impl IdleCleanup {
    pub(super) fn can_clear(&self, trees: &Trees) -> bool {
        !trees.config().checkout_only && !self.exhausted && self.cleared.len() < MAX_IDLE_CLEARS
    }

    pub(super) fn clear_one(&mut self, trees: &Trees, tree: &TreeId, volume: &Path) {
        let (_, settings) = trees.build_volume();
        match trees.make_idle_room(tree, volume, ceiling_bytes(&settings), &self.cleared) {
            Ok(Some(id)) => {
                self.cleared.insert(id.to_string());
            }
            Ok(None) => self.exhausted = true,
            Err(error) => {
                eprintln!("ignite: could not clear idle outputs for {tree}: {error}");
                self.exhausted = true;
            }
        }
    }
}

pub(super) struct CleanupAttempt {
    candidates: BTreeSet<String>,
    result: Result<RoomReclaim>,
    outside: std::io::Result<OutsideCleanup>,
}

impl CleanupAttempt {
    /// The wait's text, whose words "before cleaning build outputs" record its time as
    /// `tree-cleanup`, apart from the shortage itself.
    fn blocker(&self, tree: &TreeId) -> Option<String> {
        match (&self.result, &self.outside) {
            (Ok(RoomReclaim::Blocked(reason)), _) => Some(reason.clone()),
            (
                _,
                Ok(OutsideCleanup {
                    blocked: Some(blocked),
                    ..
                }),
            ) => Some(format!("{blocked} before cleaning build outputs in {tree}")),
            _ => None,
        }
    }

    /// Whether a command that uses the checkout kept its outputs from being cleaned.
    fn has_reader(&self) -> bool {
        matches!(self.result, Ok(RoomReclaim::Blocked(_)))
    }

    fn reclaimed(&self) -> u64 {
        let tree = match self.result {
            Ok(RoomReclaim::Cleaned(bytes)) => bytes,
            _ => 0,
        };
        let outside = self.outside.as_ref().map_or(0, |cleanup| cleanup.reclaimed);
        tree.saturating_add(outside)
    }

    fn report(self, volume: &Path) -> (u64, Option<u64>, String) {
        let reclaimed = self.reclaimed();
        let mut reason = match self.result {
            Ok(RoomReclaim::Cleaned(_)) => "safe cleanup left insufficient space".to_owned(),
            Ok(RoomReclaim::Blocked(reason)) => reason,
            Err(error) => format!("cleanup failed: {error}"),
        };
        match self.outside {
            Ok(cleanup) => {
                if let Some(blocked) = cleanup.blocked {
                    let _ = write!(reason, "; {blocked}");
                }
            }
            Err(error) => {
                let _ = write!(reason, "; outside cache cleanup failed: {error}");
            }
        }
        match room_candidate_bytes(volume, &self.candidates) {
            Ok(0) => (
                reclaimed,
                Some(0),
                format!("{reason}; no eligible configured outputs remain"),
            ),
            Ok(bytes) => (reclaimed, Some(bytes), reason),
            Err(error) => (
                reclaimed,
                None,
                format!("{reason}; could not measure configured outputs: {error}"),
            ),
        }
    }
}

fn shortfall(
    tree: &TreeId,
    product: &str,
    volume: &Path,
    free: u64,
    reserved: u64,
    (predicted, measured): (u64, u64),
    cleanup: Option<(CleanupAttempt, u64)>,
) -> (Error, DiskObservation) {
    let (reclaimed, reclaimable, reason) = cleanup.map_or_else(
        || (0, Some(0), "no tree cleanup is available".to_owned()),
        |(attempt, earlier)| {
            let (reclaimed, reclaimable, reason) = attempt.report(volume);
            (reclaimed.saturating_add(earlier), reclaimable, reason)
        },
    );
    let at = crate::steps::current().map_or(Timestamp::EPOCH, |activity| activity.now());
    let shortage = DiskObservation::Refused {
        admission: DiskAdmission {
            at,
            product: product.to_owned(),
            free_bytes: free,
            predicted_growth_bytes: predicted,
            reserved_bytes: reserved,
            measured_growth_bytes: Some(measured),
        },
        reclaimable_bytes: reclaimable,
        reclaimed_bytes: reclaimed,
        reason: reason.clone(),
    };
    let reclaimable = reclaimable.map_or_else(|| "unknown".to_owned(), |bytes| bytes.to_string());
    let detail = format!(
        "{DISK_ADMISSION_PREFIX}{free} free bytes, {predicted} estimated bytes ({measured} measured), \
         {reserved} reserved bytes, {reclaimable} reclaimable bytes in configured outputs, \
         {reclaimed} bytes reclaimed; {reason}",
    );
    let error = Error::Conflict(format!(
        "{product} in {tree} needs {} GB free, the most its recent builds on \
         this machine added to the volume at {}, but only {} GB is free and no \
         other build here could free space: free {} GB more on that volume or \
         give the machine a larger disk\n{detail}",
        gb(measured),
        volume.display(),
        gb(free),
        gb(measured - free),
    ));
    (error, shortage)
}

impl BuildManager {
    pub(super) fn cleanup_retries(&self, product: &str, trees: Option<&Trees>) -> u8 {
        let configured = self.room_outputs.contains_key(product)
            || trees.is_some_and(|trees| trees.config().outside_reclaim.get().is_some());
        let cloud_gate = crate::steps::current().is_some_and(
            |activity| matches!(activity.kind(), crate::steps::Kind::Verb(verb) if is_cloud_gate(verb)),
        );
        if configured && cloud_gate {
            CLEANUP_RECHECKS
        } else {
            0
        }
    }

    /// The output directories of the other builds in flight in `tree`.
    fn other_outputs(&self, tree: &TreeId, own: Option<&FlightKey>) -> Vec<String> {
        lock(&self.state)
            .flights
            .iter()
            .filter(|(key, _)| Some(*key) != own && key.0.tree == *tree)
            .flat_map(|(_, flight)| flight.outputs.iter().cloned())
            .collect()
    }

    /// Deletes the directories that `[pool.cloud] discard_first` lists for the build `own`,
    /// one at a time, while the disk has less than the checkout's headroom beside what a cold
    /// build may add. The cleanup that follows then finds room and keeps the incremental caches.
    ///
    /// A build pack of the game's crates fills most of a small container's disk, and an Ignite
    /// change builds none of them. The cleanup deletes the largest incremental caches first,
    /// which are those of the crates being changed: a one-line edit to a crate that the others
    /// use then takes 294 CPU-seconds to build in place of 33.
    pub(super) fn discard_unneeded(
        &self,
        trees: &Trees,
        tree: &TreeId,
        requested: &[String],
        own: Option<&FlightKey>,
    ) {
        let configured = own.and_then(|(request, _)| self.discard_first.get(&request.product));
        let (Some(outputs), true) = (configured, trees.config().checkout_only) else {
            return;
        };
        let Some(path) = trees.path(tree) else {
            return;
        };
        let growth = match self.build_basis(own) {
            (Some(false), most) if most < u64::MAX => most,
            _ => 0,
        };
        let enough = trees.config().checkout_headroom.saturating_add(growth);
        let short = || {
            self.probe()
                .available(&path)
                .is_some_and(|free| free < enough)
        };
        if !short() {
            return;
        }
        let allowed = trees.room_candidates(outputs, requested, &self.other_outputs(tree, own));
        for output in outputs.iter().filter(|output| allowed.contains(*output)) {
            if !short() {
                break;
            }
            if let Err(error) = trees.discard_output(tree, output) {
                eprintln!("ignite: could not discard {output} in {tree}: {error}");
            }
        }
    }

    /// Try independent caches while they can cover the build's known growth or the floor
    /// for starting in a busy checkout. Whole-tree cleanup may have to wait for a check that
    /// holds the tree but uses none of these caches.
    pub(super) fn reclaim_before_prepare(
        &self,
        trees: &Trees,
        tree: &TreeId,
        path: &Path,
        requested: &[String],
        own: Option<&FlightKey>,
        growth: u64,
    ) {
        let headroom = trees.config().checkout_headroom / 2;
        if !trees.config().checkout_only || headroom == 0 {
            return;
        }
        let floor = headroom.max(growth);
        let short = || {
            self.probe()
                .available(path)
                .is_some_and(|free| free < floor)
        };
        if !short() {
            return;
        }
        if let Err(error) = trees.reclaim_outside_cache(tree, None, &short) {
            eprintln!("ignite: could not reclaim outside caches in {tree}: {error}");
        }
        let Some(outputs) = own.and_then(|(request, _)| self.room_outputs.get(&request.product))
        else {
            return;
        };
        let candidates = trees.room_candidates(outputs, requested, &self.other_outputs(tree, own));
        for output in candidates {
            if !short() {
                break;
            }
            if let Err(error) = trees.discard_unlinked(tree, &output, &mut BTreeSet::new()) {
                eprintln!("ignite: could not discard {output} in {tree}: {error}");
            }
        }
    }

    /// Reclaims unused caches and idle configured outputs while another build is running in a
    /// single-tree cloud checkout. Every step takes only the shared tree lock and skips outputs
    /// or Cargo profiles held by running builds or checks, crediting freed bytes to running
    /// builds' reservations so admission sees the new room immediately.
    pub(super) fn reclaim_beside_running(
        &self,
        (trees, requested): (&Trees, &[String]),
        tree: &TreeId,
        path: &Path,
        own: Option<&FlightKey>,
        (deficit, estimate_bytes): (u64, u64),
        stopped: &dyn Fn() -> bool,
    ) -> u64 {
        let short = || {
            if stopped() {
                return false;
            }
            let Some(free) = self.probe().available(path) else {
                return false;
            };
            let reserved = lock(&self.state).reserved_by_others(own, free);
            free < estimate_bytes.saturating_add(reserved)
        };
        let mut reclaimed = 0_u64;
        if let Some(outputs) = own.and_then(|(request, _)| self.discard_first.get(&request.product))
        {
            let allowed = trees.room_candidates(outputs, requested, &self.other_outputs(tree, own));
            for output in outputs.iter().filter(|output| allowed.contains(*output)) {
                if !short() {
                    return reclaimed;
                }
                match trees.discard_output(tree, output) {
                    Ok(bytes) => reclaimed = reclaimed.saturating_add(bytes),
                    Err(error) => {
                        eprintln!("ignite: could not discard {output} in {tree}: {error}");
                    }
                }
            }
        }
        if !short() {
            return reclaimed;
        }
        match trees.reclaim_busy_caches(tree, deficit.saturating_sub(reclaimed)) {
            Ok(bytes) => reclaimed = reclaimed.saturating_add(bytes),
            Err(error) => {
                eprintln!("ignite: could not trim unused caches in {tree}: {error}");
            }
        }
        if !short() {
            return reclaimed;
        }
        match trees.reclaim_outside_cache(tree, None, &short) {
            Ok(cleanup) => reclaimed = reclaimed.saturating_add(cleanup.reclaimed),
            Err(error) => {
                eprintln!("ignite: could not reclaim outside caches in {tree}: {error}");
            }
        }
        if !short() {
            return reclaimed;
        }
        if let Some(outputs) = own.and_then(|(request, _)| self.room_outputs.get(&request.product))
        {
            let candidates =
                trees.room_candidates(outputs, requested, &self.other_outputs(tree, own));
            for output in candidates {
                if !short() {
                    break;
                }
                match trees.discard_unlinked(tree, &output, &mut BTreeSet::new()) {
                    Ok(bytes) => reclaimed = reclaimed.saturating_add(bytes),
                    Err(error) => {
                        eprintln!("ignite: could not discard {output} in {tree}: {error}");
                    }
                }
            }
        }
        reclaimed
    }

    pub(super) fn reclaim(
        &self,
        (trees, requested): (&Trees, &[String]),
        tree: &TreeId,
        own: Option<&FlightKey>,
        (free, deficit): (u64, u64),
        may_discard: impl Fn() -> bool,
    ) -> CleanupAttempt {
        let configured = own.and_then(|(request, _)| self.room_outputs.get(&request.product));
        let candidates = configured.map_or_else(BTreeSet::new, |outputs| {
            trees.room_candidates(outputs, requested, &self.other_outputs(tree, own))
        });
        let result = trees.reclaim_for_room(tree, (free, deficit), &candidates, &may_discard);
        let outside = trees.reclaim_outside_cache(tree, None, &may_discard);
        CleanupAttempt {
            candidates,
            result,
            outside,
        }
    }
}
