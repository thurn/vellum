//! Where a command's waiting time went, kept so that a review of slow landings can see it.
//!
//! A wait used to exist only while it lasted, as the text `ignite wait` printed. Its time went
//! into whatever step held it: a landing that waited ten minutes for a shell parked in its tree
//! before it could clean the tree's build outputs recorded those minutes as listing a family,
//! and the hub's records showed only a gap. Now each verb charges the time it spends waiting to
//! the innermost wait at each moment, sorted into a few causes ([`cause`]), and when the verb
//! finishes, the daemon sends one record per cause: verb `wait`, the cause as its family, and
//! the seconds as its wall time, under the verb's ticket, session and tree.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use ignite_core::ids::Handle;
use ignite_core::protocol::cloud::CloudGateSample;
use ignite_core::protocol::host::RefuseStopReply;
use ignite_core::protocol::hub::{DiskAdmission, DiskObservation, PackTaken};
use ignite_core::time::Timestamp;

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
    /// The seconds of [`OTHER`] by the wait's text.
    unrecognized: BTreeMap<String, f64>,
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
        self.waited.charge(&self.waits, now);
        if let Some(timing) = &mut self.timing {
            timing.charge(&self.waits, now);
        }
    }
}

impl Tally {
    /// Charges the time since the last change to the innermost of `waits`, which are about to
    /// change. Call it before every change to an activity's waits.
    pub(super) fn charge(&mut self, waits: &[Wait], now: Timestamp) {
        if let (Some(since), Some(innermost)) = (self.since, waits.last())
            && !(innermost.mirrored && innermost.what.starts_with(BUILDING_PREFIX))
        {
            let seconds = now.seconds_since(since).max(0.0);
            *self.by.entry(innermost.cause.clone()).or_default() += seconds;
            if innermost.cause == OTHER {
                *self.unrecognized.entry(innermost.what.clone()).or_default() += seconds;
            }
        }
        self.since = Some(now);
    }
}

/// The cause of a wait whose text [`cause`] does not know. Its record keeps the text.
pub(crate) const OTHER: &str = "other";

/// How many texts a record of [`OTHER`] keeps, those waited for longest.
const TEXTS_KEPT: usize = 5;

/// The cause a wait's text names. The texts come from the daemon's own wait sites, and a test
/// holds one example of each.
#[must_use]
pub fn cause(what: &str, cores: bool) -> Cow<'static, str> {
    if let Some(name) = what.strip_prefix(RESOURCE_PREFIX) {
        return Cow::Owned(format!("resource:{name}"));
    }
    let has = |part: &str| what.contains(part);
    // Before the others, because the text also names families, as the next one does checks.
    if what.starts_with(crate::build::holders::OWN) {
        return Cow::Borrowed("outputs-in-use");
    }
    // First, because the text also names checks, whose names could hold any of the words below.
    Cow::Borrowed(if what.starts_with("the fleet's answer about ") {
        "verification"
    } else if what.starts_with("the protected landing of ") {
        "protected-landing"
    } else if cores || has(" cores") {
        "cores"
    } else if has("before unpacking a cloud build pack") {
        "build-pack"
    } else if has("published products in use") {
        "outputs-in-use"
    } else if has("build directories to be copied") || has("a build directory copy") {
        "tree-copy"
    } else if has("before cleaning build outputs") || has("disk cleanup") {
        "tree-cleanup"
    } else if has("build slot") {
        "build-slot"
    } else if has("disk space") {
        "disk-space"
    } else if has("lease, which another landing holds") {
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
    /// Seconds by cause, each over zero, in name order.
    pub by: Vec<(Cow<'static, str>, f64)>,
    /// What the time under [`OTHER`] was spent waiting for, such as `80 s: a reply`.
    pub unrecognized: Option<String>,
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
    state.waited.charge(&state.waits, now);
    let by = std::mem::take(&mut state.waited.by)
        .into_iter()
        .filter(|(cause, s)| {
            if matches!(cause.as_ref(), "hub" | "listing") {
                *s >= 60.0
            } else {
                *s >= 0.5 || (*cause == "disk-space" && !state.waited.disk_admissions.is_empty())
            }
        })
        .collect();
    let mut texts: Vec<_> = std::mem::take(&mut state.waited.unrecognized)
        .into_iter()
        .collect();
    texts.sort_by(|a, b| b.1.total_cmp(&a.1));
    texts.truncate(TEXTS_KEPT);
    let texts: Vec<_> = texts
        .into_iter()
        .map(|(what, seconds)| format!("{seconds:.0} s: {what}"))
        .collect();
    FinishedVerb {
        unrecognized: (!texts.is_empty()).then(|| texts.join("; ")),
        verb: verb.to_owned(),
        work: state.work.clone(),
        handle: state.handle.clone(),
        started: activity.started,
        at: now,
        stop_requested: state.stop == Stop::Asked,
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

pub(super) fn emit(finished: FinishedVerb) {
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
            let id = activity.push_wait(what, false, progress, build_wait);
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

    /// The seconds waited so far by cause, the wait still open included, for the host to keep
    /// in case the daemon restarts before the verb ends.
    pub(crate) fn waits_so_far(&self) -> Vec<(String, f64)> {
        let mut state = lock(&self.state);
        state.charge_waits(self.clock.now());
        let by = &state.waited.by;
        by.iter().map(|(c, s)| (c.to_string(), *s)).collect()
    }

    /// Adds the waits an earlier daemon recorded for this verb.
    pub(crate) fn resume_waits(&self, by: Vec<(String, f64)>) {
        let mut state = lock(&self.state);
        for (cause, seconds) in by {
            *state.waited.by.entry(Cow::Owned(cause)).or_default() += seconds;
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
        let Some((activity, id)) = &self.held else {
            return;
        };
        let mut state = lock(&activity.state);
        let now = activity.clock.now();
        let Some(index) = state.waits.iter().position(|wait| wait.id == *id) else {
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
        let cause = build_wait.map_or_else(|| cause(what, false), BuildWait::cause);
        let changed_text = state.waits[index].what != what;
        if changed_text || state.waits[index].cause != cause {
            state.charge_waits(now);
            state.waits[index].cause = cause;
        }
        if changed_text {
            what.clone_into(&mut state.waits[index].what);
            let line = format!("waiting for {what}");
            state
                .observers
                .retain(|observer| observer.send(line.clone()).is_ok());
        }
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
    use super::cause;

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
    fn each_wait_the_daemon_shows_has_a_cause() {
        let cases = [
            ("8 cores for idle work", "cores"),
            ("this tree's build directories to be copied", "tree-copy"),
            (
                "a build directory copy before cleaning build outputs in tree-04",
                "tree-copy",
            ),
            (
                "tail (PID 4) before cleaning build outputs in tree-04, leased to s",
                "tree-cleanup",
            ),
            ("checkout or disk cleanup in tree-04 to end", "tree-cleanup"),
            ("a build slot for tree-04", "build-slot"),
            (
                "disk space: 20.0 GB free, under the 30.0 GB tests may need (half the tree ceiling) plus 0.0 GB that running builds may still write",
                "disk-space",
            ),
            (
                "the landing-2 lease, which another landing holds",
                "landing-tree",
            ),
            (
                "the staging lease: it is the turn of t.9, which has lost 2 passes",
                "landing-turn",
            ),
            (
                "the protected landing of t.lock, which this change conflicts with, to end",
                "protected-landing",
            ),
            ("land-1 to release the idle job lock", "lock"),
            (
                "the fleet's answer about unit:lock on staging (Tverify), for up to 30 minutes",
                "verification",
            ),
            (
                "commands using the build directories in checkout before unpacking a cloud build pack",
                "build-pack",
            ),
            ("published products in use in tree-07", "outputs-in-use"),
            ("the hub for check history", "hub"),
            ("listing check families", "listing"),
            // A resource's name can hold any of the other words.
            ("the shared resource lock-vm", "resource:lock-vm"),
            ("something new", "other"),
        ];
        for (what, expected) in cases {
            assert_eq!(cause(what, false), expected, "{what}");
        }
        assert_eq!(cause("anything", true), "cores");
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

    /// A cause of its own needs no text. A wait that no cause names keeps its text in the
    /// record, so that it can be explained from the hub.
    #[test]
    fn an_unrecognized_wait_keeps_its_text_in_its_record() {
        use ignite_core::fakes::FakeHub;
        use ignite_core::ids::MachineId;

        let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
        let steps = Steps::new(clock.clone());
        let test = steps.begin(Kind::Verb("test".to_owned()), Work::default());
        let entered = test.enter();
        for (what, seconds) in [
            ("a short thing", 2.0),
            ("something new", 80.0),
            (
                "commands using the build directories in checkout before unpacking a cloud build pack",
                30.0,
            ),
        ] {
            let _waiting = waiting(what);
            clock.advance(seconds);
        }
        drop(entered);
        let hub = Arc::new(FakeHub::default());
        let cache = crate::cache::ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            hub.clone(),
            MachineId::new("cloud-machine").unwrap(),
            clock,
        );
        cache.record_waits_and_disk(&test.test_snapshot(), "version");
        let waits: Vec<_> = hub
            .stored_records()
            .into_iter()
            .filter(|record| record.verb == "wait")
            .map(|record| (record.family.unwrap(), record.wall_s, record.waiting_for))
            .collect();
        assert_eq!(
            waits,
            [
                ("test:build-pack".to_owned(), 30.0, None),
                (
                    "test:other".to_owned(),
                    82.0,
                    Some("80 s: something new; 2 s: a short thing".to_owned())
                ),
            ]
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

    #[test]
    fn hub_and_listing_waits_over_a_minute_are_recorded() {
        use ignite_core::fakes::FakeHub;
        use ignite_core::ids::MachineId;

        let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
        let steps = Steps::new(clock.clone());
        let hub = Arc::new(FakeHub::default());
        let cache = crate::cache::ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            hub.clone(),
            MachineId::new("cloud-machine").unwrap(),
            clock.clone(),
        );
        let run_land = |hub_s: f64, list_s: f64| {
            let verb = steps.begin(Kind::Verb("land".to_owned()), Work::default());
            let entered = verb.enter();
            {
                let _h = waiting("the hub for check history");
                clock.advance(hub_s);
            }
            {
                let _l = waiting("listing check families");
                clock.advance(list_s);
            }
            // A read that gives up returns early, past the end of its wait.
            let _ = (|| -> Option<()> {
                let _h = waiting("the hub for check history");
                clock.advance(hub_s);
                None?;
                unreachable!()
            })();
            drop(entered);
            cache.record_waits_and_disk(&verb.test_snapshot(), "version");
        };
        run_land(15.0, 45.0);
        assert!(hub.stored_records().iter().all(|r| r.verb != "wait"));
        run_land(35.0, 75.0);
        let waits: Vec<_> = hub
            .stored_records()
            .into_iter()
            .filter(|r| r.verb == "wait")
            .map(|r| (r.family.unwrap(), r.wall_s))
            .collect();
        assert_eq!(
            waits,
            [
                ("land:hub".to_owned(), 70.0),
                ("land:listing".to_owned(), 75.0)
            ]
        );
    }
}
