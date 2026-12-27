//! Where a command's waiting time went, kept so that a review of slow landings can see it.
//!
//! A wait used to exist only while it lasted, as the text `ignite wait` printed. Its time went
//! into whatever step held it: a landing that waited ten minutes for a shell parked in its tree
//! before it could clean the tree's build outputs recorded those minutes as listing a family,
//! and the hub's records showed only a gap. Now each verb charges the time it spends waiting to
//! the innermost wait at each moment, sorted into a few causes ([`cause`]), and when the verb
//! finishes, the daemon sends one record per cause or timed interval: verb `wait`, the cause as
//! its family and the seconds as its wall time, under the verb's ticket, session and tree.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use ignite_core::ids::Handle;
use ignite_core::protocol::cloud::CloudGateSample;
use ignite_core::protocol::host::RefuseStopReply;
use ignite_core::protocol::hub::{DiskAdmission, DiskObservation, PackTaken};
use ignite_core::time::Timestamp;

use super::uncovered::STEP;
use super::{Activity, Kind, State, Stop, Wait, Work, current, lock};
use crate::build::BuildProgress;

/// The host's status reply while a managed build is in flight. The host records its
/// actual waits separately. Time spent compiling must not count as waiting.
pub(crate) const BUILDING_PREFIX: &str = "building ";

/// The seconds a piece of work has spent in each cause of waiting so far.
#[derive(Default)]
pub(super) struct Tally {
    since: Option<Timestamp>,
    by: BTreeMap<Cow<'static, str>, f64>,
    details: details::Details,
    intervals: Intervals,
    min_free_bytes: Option<u64>,
    container: ContainerUse,
    disk_admissions: Vec<DiskAdmission>,
    disk_refusals: Vec<DiskObservation>,
}

/// What a cloud session's container used during a verb, beside the lowest free disk space:
/// the most memory in use and the volume's size at any sample, and the build packs unpacked.
/// It stays empty on a fleet machine, which sets no [`ContainerProbe`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContainerUse {
    /// Whether a probe ran, so an empty `packs` means that none were taken.
    pub measured: bool,
    pub peak_memory_bytes: Option<u64>,
    pub disk_total_bytes: Option<u64>,
    pub packs: Vec<PackTaken>,
}

/// One reading of a cloud container: the memory in use, and what files on the checkout's volume
/// can use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContainerReading {
    pub used_memory_bytes: Option<u64>,
    pub disk_total_bytes: Option<u64>,
}

pub type ContainerProbe = dyn Fn() -> ContainerReading + Send + Sync;

static CONTAINER: OnceLock<Box<ContainerProbe>> = OnceLock::new();

/// Reads the container at each disk sample of a `check` or `land` verb. A cloud session's
/// daemon sets it once, at start, so a review of cloud landings sees their peak memory and disk.
pub fn measure_container(probe: Box<ContainerProbe>) {
    let _ = CONTAINER.set(probe);
}

impl ContainerUse {
    fn observe(&mut self, reading: ContainerReading) {
        self.measured = true;
        let most = |old: Option<u64>, new: Option<u64>| match (old, new) {
            (Some(old), Some(new)) => Some(old.max(new)),
            (old, new) => old.or(new),
        };
        self.peak_memory_bytes = most(self.peak_memory_bytes, reading.used_memory_bytes);
        self.disk_total_bytes = most(self.disk_total_bytes, reading.disk_total_bytes);
    }
}

impl State {
    pub(super) fn charge_waits(&mut self, now: Timestamp) {
        self.charge_tally(now);
        if let Some(timing) = &mut self.timing {
            timing.charge(&self.waits, now);
        }
    }
}

impl Tally {
    /// Charges the time since the last change to the innermost non-building wait in `waits`,
    /// which are about to change, or with no wait at all to the uncovered `step`. A gate lists its
    /// families while it builds what they need, and that build has a record of its own, so its
    /// time is not charged to the listing around it.
    pub(super) fn charge(&mut self, waits: &[Wait], step: Option<&str>, now: Timestamp) {
        let builds = |wait: &Wait| wait.mirrored && wait.what.starts_with(BUILDING_PREFIX);
        let building = waits.iter().any(builds);
        if let (Some(since), Some(innermost)) = (
            self.since,
            waits
                .iter()
                .rev()
                .find(|wait| !(builds(wait) || building && wait.cause == "listing")),
        ) {
            let seconds = now.seconds_since(since).max(0.0);
            *self.by.entry(innermost.cause.clone()).or_default() += seconds;
            let reason = innermost.detail.as_deref().unwrap_or(&innermost.what);
            self.charge_interval(&innermost.cause, reason, since, now);
            self.details.charge(&innermost.cause, reason, seconds);
        } else if let (Some(since), Some(step), true) = (self.since, step, waits.is_empty()) {
            let seconds = now.seconds_since(since).max(0.0);
            *self.by.entry(Cow::Borrowed(STEP)).or_default() += seconds;
            self.charge_interval(STEP, step, since, now);
        }
        self.since = Some(now);
    }
}

/// The cause of a wait whose text [`cause`] does not know. Its record keeps the text.
pub(crate) const OTHER: &str = "other";

mod details;
pub(crate) use details::{
    Intervals, WaitInterval, between_passes, send_before_landing, waiting_for_hub,
};

/// The cause a wait's text names. A test holds an example of each text that the daemon uses.
#[must_use]
pub fn cause(what: &str, cores: bool) -> Cow<'static, str> {
    if let Some(name) = what.strip_prefix(RESOURCE_PREFIX) {
        return Cow::Owned(format!("resource:{name}"));
    }
    if what.starts_with(DISK_RECLAIM) {
        return Cow::Borrowed("disk-reclaim");
    }
    let has = |part: &str| what.contains(part);
    // Before the others, because the text also names families, as the next one does checks.
    if what.starts_with(crate::build::holders::OWN) || what.starts_with("published products in use")
    {
        return Cow::Borrowed("outputs-in-use");
    }
    // First, because the text also names checks, which could hold any of the words below.
    Cow::Borrowed(if what.starts_with("the fleet's answer about ") {
        "verification"
    } else if what.starts_with("the protected landing of ") {
        "protected-landing"
    } else if what.starts_with("the landing of ") {
        "comparison"
    } else if cores {
        "cores"
    } else if has("before unpacking a cloud build pack") {
        "build-pack"
    } else if has("published products in use") {
        "outputs-in-use"
    } else if has("build directories to be copied") || has("a build directory copy") {
        "tree-copy"
    } else if has("before cleaning build outputs") || has("disk cleanup") {
        "tree-cleanup"
    } else if has(" cores") {
        "cores"
    } else if has("build slot") {
        "build-slot"
    } else if has("disk space") {
        "disk-space"
    } else if has("lease, which another landing holds") || what == "a free landing tree" {
        "landing-tree"
    } else if has(" lease: it is the turn of ") {
        "landing-turn"
    } else if what.starts_with("the hub") {
        "hub"
    } else if what.starts_with("listing ") {
        "listing"
    } else if has("lock") {
        "lock"
    } else {
        OTHER
    })
}

/// Starts the text of the time spent deleting outputs on a short disk. It is not a wait for
/// anything else, but it holds up the build or check that asked for the space.
pub(crate) const DISK_RECLAIM: &str = "disk reclaim:";

const RESOURCE_PREFIX: &str = "the shared resource ";

/// The text of a wait for a shared resource of the machine that other commands hold.
pub(crate) fn resource_wait(name: &str) -> String {
    format!("{RESOURCE_PREFIX}{name}")
}

/// Waiting for a reusable result costs differently from waiting for a directory
/// before starting another build. Record the decision where the manager makes it.
#[derive(Clone, Copy)]
pub(crate) enum BuildWait {
    Shared,
    Outputs,
    PrebuildOutputs,
}

impl BuildWait {
    pub(super) fn cause(self) -> Cow<'static, str> {
        Cow::Borrowed(match self {
            Self::Shared => "shared-build",
            Self::Outputs => "build-outputs",
            Self::PrebuildOutputs => "lease-build",
        })
    }
}

/// When a verb ran and what it waited for.
#[derive(Clone, Debug, PartialEq)]
pub struct FinishedVerb {
    pub verb: String,
    pub work: Work,
    pub handle: Option<Handle>,
    pub started: Timestamp,
    pub at: Timestamp,
    pub stop_requested: bool,
    /// Whether the verb goes on after this (see [`Activity::waits_before_landing`]).
    pub(crate) goes_on: bool,
    /// Seconds by cause, each over zero, in name order.
    pub by: Vec<(Cow<'static, str>, f64)>,
    /// The longest blockers within each cause, with their durations.
    pub details: BTreeMap<&'static str, String>,
    pub(crate) intervals: Intervals,
    /// Outer None means disk sampling was disabled, inner None means every probe failed.
    pub disk_minimum: Option<Option<u64>>,
    pub disk_admissions: Vec<DiskAdmission>,
    pub disk_refusals: Vec<DiskObservation>,
    pub container: ContainerUse,
}

type Sink = Box<dyn Fn(FinishedVerb) + Send + Sync>;

static SINK: OnceLock<Sink> = OnceLock::new();

/// Sends completed verb timing to `sink`. The daemon sets it once, at start.
pub fn send_to(sink: Sink) {
    let _ = SINK.set(sink);
}

/// Takes the timing while the activity's state is locked, before ending it.
pub(super) fn finished(activity: &Activity, state: &mut State) -> Option<FinishedVerb> {
    let Kind::Verb(verb) = &activity.kind else {
        return None;
    };
    SINK.get()?;
    Some(snapshot(activity, state, verb))
}

fn snapshot(activity: &Activity, state: &mut State, verb: &str) -> FinishedVerb {
    let now = activity.clock.now();
    state.charge_tally(now);
    let by = std::mem::take(&mut state.waited.by)
        .into_iter()
        .filter(|(cause, s)| {
            if cause.as_ref() == "hub" {
                *s >= 15.0
            } else if cause.as_ref() == "listing" {
                *s >= 60.0
            } else {
                *s >= 0.5 || (*cause == "disk-space" && !state.waited.disk_admissions.is_empty())
            }
        })
        .collect();
    FinishedVerb {
        details: std::mem::take(&mut state.waited.details).summaries(),
        intervals: std::mem::take(&mut state.waited.intervals),
        verb: verb.to_owned(),
        work: state.work.clone(),
        handle: state.handle.clone(),
        started: activity.started,
        at: now,
        stop_requested: state.stop == Stop::Asked,
        goes_on: false,
        by,
        disk_minimum: activity
            .disk_probe
            .as_ref()
            .map(|_| state.waited.min_free_bytes),
        disk_admissions: std::mem::take(&mut state.waited.disk_admissions),
        disk_refusals: std::mem::take(&mut state.waited.disk_refusals),
        container: std::mem::take(&mut state.waited.container),
    }
}

pub(crate) fn emit(finished: FinishedVerb) {
    if let Some(sink) = SINK.get() {
        sink(finished);
    }
}

/// The blocking command's progress and when this wait first depended on it.
#[derive(Clone)]
pub(super) struct BuildBlocker {
    pub(super) progress: Arc<BuildProgress>,
    pub(super) since: Timestamp,
}

/// Progress from the blocking command supplies more information than the mirrored host wait text.
pub(crate) fn waiting_with_progress(
    what: &str,
    progress: Option<Arc<BuildProgress>>,
    build_wait: Option<BuildWait>,
) -> Waiting {
    Waiting {
        held: current().map(|activity| {
            let id = activity.push_wait(what, false, progress, build_wait, None);
            (activity, id)
        }),
    }
}

/// Set the recorded reason at the same instant as the live wait.
pub(crate) fn waiting_for_cores_with_reason(what: &str, reason: Option<String>) -> Waiting {
    waiting_with_detail(what, true, reason)
}

pub(crate) fn waiting_with_detail(what: &str, cores: bool, detail: Option<String>) -> Waiting {
    Waiting {
        held: current().map(|activity| {
            let id = activity.push_wait(what, cores, None, None, detail);
            (activity, id)
        }),
    }
}

pub(super) type DiskProbe = dyn Fn() -> Option<u64> + Send + Sync;

pub(crate) fn observe_free_bytes(free: Option<u64>) {
    if let Some(activity) = current().filter(|activity| activity.disk_probe.is_some()) {
        lock(&activity.state).waited.observe_free_bytes(free);
    }
}

/// Notes that the calling thread's verb unpacked a build pack from the mirror.
pub(crate) fn observe_pack(pack: PackTaken) {
    // The host unpacks build products. The cloud child can also unpack deferred folders
    // for a check family, even though only the host probes the volume.
    if let Some(activity) = current() {
        lock(&activity.state).waited.container.packs.push(pack);
    }
}

pub(crate) fn disk_admission(
    product: &str,
    free_bytes: u64,
    predicted_growth_bytes: u64,
    reserved_bytes: u64,
    measured_growth_bytes: Option<u64>,
) {
    if let Some(activity) = current().filter(|activity| activity.disk_probe.is_some()) {
        lock(&activity.state)
            .waited
            .disk_admissions
            .push(DiskAdmission {
                at: activity.clock.now(),
                product: product.to_owned(),
                free_bytes,
                predicted_growth_bytes,
                reserved_bytes,
                measured_growth_bytes,
            });
    }
}

pub(crate) fn disk_refusal(observation: impl FnOnce(Timestamp) -> DiskObservation) {
    if let Some(activity) = current().filter(|activity| activity.disk_probe.is_some()) {
        lock(&activity.state)
            .waited
            .disk_refusals
            .push(observation(activity.clock.now()));
    }
}

impl Tally {
    fn observe_free_bytes(&mut self, free: Option<u64>) {
        if let Some(free) = free {
            self.min_free_bytes = Some(self.min_free_bytes.map_or(free, |low| low.min(free)));
        }
    }
}

impl Activity {
    /// A rejected push can run the gate again, so leave all the observations in the tally.
    fn cloud_gate_sample(&self) -> Option<Box<CloudGateSample>> {
        self.disk_probe.as_ref()?;
        if !matches!(&self.kind, Kind::Verb(verb) if verb == "land") {
            return None;
        }
        let state = lock(&self.state);
        let container = &state.waited.container;
        Some(Box::new(CloudGateSample {
            started: self.started,
            at: self.clock.now(),
            min_free_bytes: state.waited.min_free_bytes,
            total_bytes: container.disk_total_bytes,
            peak_memory_bytes: container.peak_memory_bytes,
            packs: (container.measured && container.packs.len() <= CloudGateSample::MAX_PACKS)
                .then(|| container.packs.clone()),
            ignite: String::new(),
        }))
    }

    /// A landing saves the host's measurements at the point that stopping becomes unsafe.
    pub(crate) fn refuse_with_sample(&self, reason: &str) -> RefuseStopReply {
        if self.stop_requested() {
            return RefuseStopReply::default();
        }
        let mut reply = self.keeper.get().map_or_else(
            || RefuseStopReply {
                refused: true,
                cloud_gate: self.cloud_gate_sample(),
            },
            |keeper| keeper.refuse_stop(reason),
        );
        if !reply.refused {
            let _ = self.request_stop();
            return RefuseStopReply::default();
        }
        let mut state = lock(&self.state);
        if state.stop.asked() {
            return RefuseStopReply::default();
        }
        state.stop = Stop::Refused(reason.to_owned());
        if self.keeper.get().is_some()
            && let Some(sample) = &mut reply.cloud_gate
            && let Some(packs) = &mut sample.packs
        {
            let local = &state.waited.container.packs;
            if packs.len() + local.len() <= CloudGateSample::MAX_PACKS {
                packs.extend_from_slice(local);
            } else {
                sample.packs = None;
            }
        }
        reply
    }

    pub(super) fn sample_disk(&self, state: &mut State) {
        if let Some(probe) = &self.disk_probe {
            state.waited.observe_free_bytes(probe());
            if let Some(container) = CONTAINER.get() {
                state.waited.container.observe(container());
            }
        }
    }

    pub(crate) fn update_wait_with_reason(
        &self,
        id: u64,
        what: &str,
        progress: Option<&Arc<BuildProgress>>,
        build_wait: Option<BuildWait>,
        detail: Option<String>,
    ) {
        let mut state = lock(&self.state);
        let now = self.clock.now();
        let Some(index) = state.waits.iter().position(|wait| wait.id == id) else {
            return;
        };
        match progress {
            Some(progress)
                if state.waits[index]
                    .blocker
                    .as_ref()
                    .is_none_or(|old| !Arc::ptr_eq(&old.progress, progress)) =>
            {
                state.waits[index].blocker = Some(BuildBlocker {
                    progress: Arc::clone(progress),
                    since: now,
                });
            }
            Some(_) => (),
            None => state.waits[index].blocker = None,
        }
        let cores = state.waits[index].cores;
        let cause = build_wait.map_or_else(|| cause(what, cores), BuildWait::cause);
        let changed_text = state.waits[index].what != what;
        if changed_text || state.waits[index].cause != cause || state.waits[index].detail != detail
        {
            state.charge_waits(now);
            state.waits[index].cause = cause;
            state.waits[index].detail = detail;
        }
        if changed_text {
            what.clone_into(&mut state.waits[index].what);
            let line = format!("waiting for {what}");
            state
                .observers
                .retain(|observer| observer.send(line.clone()).is_ok());
        }
    }

    #[cfg(test)]
    pub(crate) fn test_snapshot(&self) -> FinishedVerb {
        let Kind::Verb(verb) = &self.kind else {
            panic!("expected a verb")
        };
        snapshot(self, &mut lock(&self.state), verb)
    }

    #[cfg(test)]
    pub(crate) fn waited_for(&self, cause: &str) -> Option<f64> {
        lock(&self.state).waited.by.get(cause).copied()
    }

    /// The blocking command and the last progress that can extend the watchdog deadline.
    pub(crate) fn build_wait(&self) -> Option<(String, Timestamp)> {
        let (what, blocker) = lock(&self.state)
            .waits
            .iter()
            .rev()
            .find_map(|wait| Some((wait.what.as_str(), wait.blocker.as_ref()?)))
            .map(|(what, blocker)| (what.to_owned(), blocker.clone()))?;
        // Sampling the owner after releasing the waiter's lock also works if they share
        // an activity, as with concurrent build requests from one verb.
        let at = blocker.progress.last_at(self.clock.now());
        Some((what, at.map_or(blocker.since, |at| at.max(blocker.since))))
    }
}

/// The guard [`super::waiting`] returns.
pub struct Waiting {
    pub(super) held: Option<(Arc<Activity>, u64)>,
}

impl Waiting {
    /// Names a new blocker without restarting the accounting clock of the same wait.
    pub(crate) fn update(
        &self,
        what: &str,
        progress: Option<&Arc<BuildProgress>>,
        build_wait: Option<BuildWait>,
    ) {
        self.update_with_reason(what, progress, build_wait, None);
    }

    pub(crate) fn wait_target(&self) -> Option<(Arc<Activity>, u64)> {
        self.held
            .as_ref()
            .map(|(activity, id)| (Arc::clone(activity), *id))
    }

    pub(crate) fn update_with_reason(
        &self,
        what: &str,
        progress: Option<&Arc<BuildProgress>>,
        build_wait: Option<BuildWait>,
        detail: Option<String>,
    ) {
        let Some((activity, id)) = &self.held else {
            return;
        };
        activity.update_wait_with_reason(*id, what, progress, build_wait, detail);
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        if let Some((activity, id)) = self.held.take() {
            activity.pop_wait(id);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ignite_core::fakes::FakeClock;
    use ignite_core::time::Timestamp;

    use super::super::{Kind, Steps, Work, lock, waiting};

    /// Time inside a nested wait goes to the inner wait alone, so the causes add up to the
    /// time spent waiting, and a blocker renamed partway splits the wait between causes.
    #[test]
    fn a_verbs_waits_are_charged_to_the_innermost_cause() {
        let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
        let steps = Steps::new(clock.clone());
        let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
        let entered = land.enter();
        let outer = waiting("the landing-2 lease, which another landing holds");
        clock.advance(10.0);
        let inner = waiting("tail (PID 4) before cleaning build outputs in tree-04");
        clock.advance(600.0);
        inner.update(
            "a build directory copy before cleaning build outputs in tree-04",
            None,
            None,
        );
        clock.advance(20.0);
        drop(inner);
        clock.advance(5.0);
        drop(outer);
        clock.advance(100.0);
        drop(entered);
        let by = lock(&land.state).waited.by.clone();
        assert_eq!(
            by.into_iter().collect::<Vec<_>>(),
            [
                ("landing-tree".into(), 15.0),
                ("tree-cleanup".into(), 600.0),
                ("tree-copy".into(), 20.0)
            ]
        );
    }

    #[test]
    fn a_named_owner_does_not_change_the_cause_of_an_output_or_cleanup_wait() {
        assert_eq!(
            super::cause(
                "published products in use in tree-01 held by land L-1 (shared cores)",
                false
            ),
            "outputs-in-use"
        );
        assert_eq!(
            super::cause(
                "land L-1 (shared cores) before cleaning build outputs in tree-01",
                false
            ),
            "tree-cleanup"
        );
    }

    /// A cloud landing's `disk-sample` record carries what a review of cloud gates reads: the
    /// verb's wall time, the most memory and disk the container used, and the packs it took.
    #[test]
    fn a_cloud_verb_records_its_container_peaks_and_packs() {
        use ignite_core::fakes::FakeHub;
        use ignite_core::ids::MachineId;
        use ignite_core::protocol::hub::{DiskObservation, PackTaken};
        use std::sync::atomic::{AtomicU64, Ordering};

        const GB: u64 = 1 << 30;
        static MEMORY: AtomicU64 = AtomicU64::new(GB);
        super::measure_container(Box::new(|| super::ContainerReading {
            used_memory_bytes: Some(MEMORY.load(Ordering::Relaxed)),
            disk_total_bytes: Some(100 * GB),
        }));
        let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
        let steps = Steps::new(clock.clone());
        let free = Arc::new(AtomicU64::new(60 * GB));
        let probe = free.clone();
        steps.measure_disk(move || Some(probe.load(Ordering::Relaxed)));
        let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
        let entered = land.enter();
        land.set_step("building");
        MEMORY.store(9 * GB, Ordering::Relaxed);
        free.store(20 * GB, Ordering::Relaxed);
        let pack = PackTaken {
            commit: "8c1f2ab".to_owned(),
            behind: 3,
            bytes: 4 * GB,
            refresh: true,
            omitted: Vec::new(),
        };
        super::observe_pack(pack.clone());
        clock.advance(600.0);
        land.set_step("testing");
        MEMORY.store(2 * GB, Ordering::Relaxed);
        free.store(50 * GB, Ordering::Relaxed);
        clock.advance(300.0);
        drop(entered);

        // The host returns the readings before the verb finishes. A rejected push can
        // still use the ordinary exit path with the same observations.
        let gate = land.refuse_with_sample("pushing").cloud_gate.unwrap();
        assert_eq!(gate.at.millis() - gate.started.millis(), 900_000);
        assert_eq!(gate.peak_memory_bytes, Some(9 * GB));
        assert_eq!(gate.min_free_bytes, Some(20 * GB));
        assert_eq!(gate.packs, Some(vec![pack.clone()]));
        land.allow_stop();

        let hub = Arc::new(FakeHub::default());
        let cache = crate::cache::ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            hub.clone(),
            MachineId::new("cloud-machine").unwrap(),
            clock,
        );
        cache.record_waits_and_disk(&land.test_snapshot(), "version");
        let records = hub.stored_records();
        let sample = records.iter().find(|r| r.verb == "disk-sample").unwrap();
        assert_eq!(sample.family.as_deref(), Some("land"));
        assert!((sample.wall_s - 900.0).abs() < 1e-9);
        assert_eq!(sample.peak_mb, 9 * 1024);
        assert_eq!(
            sample.disk,
            Some(DiskObservation::Progress {
                min_free_bytes: Some(20 * GB),
                total_bytes: Some(100 * GB),
                packs: Some(vec![pack]),
            })
        );
    }

    #[test]
    fn a_mirrored_build_only_charges_time_the_host_spent_waiting() {
        let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
        let steps = Steps::new(clock.clone());
        let check = steps.begin(Kind::Verb("check".to_owned()), Work::default());
        let _entered = check.enter();
        let building = ["building client in tree-01".to_owned()];
        check.report(None, &building, None, None);
        clock.advance(30.0);
        let queue = super::waiting_with_progress(
            "the build of cli in tree-01 to finish before building client",
            None,
            Some(super::BuildWait::Outputs),
        );
        check.report(None, &building, None, None);
        clock.advance(20.0);
        drop(queue);
        clock.advance(60.0);
        check.report(None, &[], None, None);
        let by = &lock(&check.state).waited.by;
        assert_eq!(by.len(), 1);
        assert_eq!(by.get("build-outputs"), Some(&20.0));
    }

    /// A core wait spanning a daemon restart, a mirrored build status, two capacity changes,
    /// more than five distinct reasons, and a mirrored core wait reconciles the whole elapsed
    /// wait to causes without double charging.
    #[test]
    fn a_core_wait_replay_across_capacity_changes_reconciles_without_double_charging() {
        let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
        let steps = Steps::new(clock.clone());
        let test = steps.begin(Kind::Verb("test".to_owned()), Work::default());
        let _entered = test.enter();

        // Resumed core wait from before a daemon restart.
        test.resume_waits(vec![ignite_store::local::rows::VerbWait {
            handle: "T-1".into(),
            cause: "cores".into(),
            seconds: 30.0,
            intervals: None,
        }]);
        // A mirrored build status while a retry test waits for cores must not mask the wait.
        test.report(None, &["building client in tree-01".to_owned()], None, None);
        let cores = super::super::waiting_for_cores("2 cores for agent work (target)");
        let (activity, wait_id) = cores.wait_target().expect("core wait is active");
        let reasons = [
            (
                "shared core pool exhausted (8 of 8 cores counted for Ignite grants, 0 for outside load)",
                20.0,
            ),
            ("lower-priority grants returning cores", 15.0),
            ("machine memory pressure", 5.0),
            ("shared cores reserved for higher-priority land work", 5.0),
            ("shared cores reserved for class floors", 5.0),
            (
                "memory budget (1024 MiB available, 2048 MiB estimated)",
                5.0,
            ),
            (
                "memory budget (1536 MiB available, 2048 MiB estimated)",
                5.0,
            ),
        ];
        for (reason, seconds) in reasons {
            activity.update_wait_with_reason(
                wait_id,
                "2 cores for agent work (target)",
                None,
                None,
                Some(reason.to_owned()),
            );
            clock.advance(seconds);
        }
        drop(cores);

        // A mirrored core wait with no detail still reconciles to its wait text.
        test.report(
            None,
            &[
                "2 cores for agent work (target)".to_owned(),
                "building client in tree-01".to_owned(),
            ],
            None,
            None,
        );
        clock.advance(10.0);
        test.report(None, &[], None, None);
        clock.advance(50.0);

        let finished = test.test_snapshot();
        assert_eq!(finished.by, [("cores".into(), 100.0)]);
        let summary = finished.details.get("cores").expect("cores breakdown");
        let accounted: u64 = summary
            .split("; ")
            .map(|part| {
                part.split(" s: ")
                    .next()
                    .expect("duration prefix")
                    .parse::<u64>()
                    .expect("integer seconds")
            })
            .sum();
        assert_eq!(accounted, 100, "breakdown must reconcile total: {summary}");
        assert!(summary.contains("30 s: before daemon restart"), "{summary}");
        assert!(
            summary.contains("20 s: shared core pool exhausted"),
            "{summary}"
        );
        assert!(
            summary.contains("15 s: lower-priority grants returning cores"),
            "{summary}"
        );
        assert!(
            summary.contains("10 s: 2 cores for agent work (target)"),
            "{summary}"
        );
        assert!(summary.contains("other reasons"), "{summary}");
    }
}
