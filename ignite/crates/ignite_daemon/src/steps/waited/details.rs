//! Wait intervals and the longest reasons for each cause.

use std::borrow::Cow;
use std::collections::BTreeMap;

use ignite_core::time::Timestamp;
use ignite_store::local::rows::VerbWait;

use super::{Activity, BUILDING_PREFIX, Handle, OTHER, Tally, Wait, current, lock};
use crate::steps::Waiting;
use crate::steps::uncovered::{EXPRESS_COMMAND, INTERRUPTED, LandingResume, STEP, step_cause};

/// A timestamp marking when a daemon last saved the waits, before any [`INTERRUPTED`] gap.
const CHECKPOINT: &str = "checkpoint";

pub(crate) type Intervals = BTreeMap<&'static str, Vec<WaitInterval>>;

/// What a landing waits for between its checks: another landing, a tree or the fleet. It asks
/// again every few seconds until the wait is over.
const BETWEEN_PASSES: &[&str] = &[
    "landing-tree",
    "landing-turn",
    "protected-landing",
    "release-queue",
    "verification",
    "comparison",
];

/// Whether `cause` is one of [`BETWEEN_PASSES`]. Its record was once a single total dated at the
/// end of the landing, so a landing that waited 14 minutes for another one showed as 14 minutes
/// without any record.
pub(crate) fn between_passes(cause: &str) -> bool {
    BETWEEN_PASSES.contains(&cause)
}

/// Shows the calling thread's work as waiting for `what`, a request to the hub. A thread that is
/// in a wait [`between_passes`] only asks whether that wait is over, so the time stays with it.
/// A landing that waited 5 minutes for a protected one was recorded as 30 waits for it with 30
/// waits for the hub between them.
pub(crate) fn waiting_for_hub(what: &str) -> Option<Waiting> {
    let thread = Some(std::thread::current().id());
    let asks = current().is_some_and(|activity| {
        let state = lock(&activity.state);
        let innermost = state.waits.iter().rev().find(|wait| wait.thread == thread);
        innermost.is_some_and(|wait| {
            // The history reader already names the family and page. Keep that detail
            // when the cloud transport names the same request without its query.
            between_passes(&wait.cause)
                || wait
                    .what
                    .strip_prefix(what)
                    .is_some_and(|rest| rest.starts_with(" ("))
        })
    });
    (!asks).then(|| crate::steps::waiting(what))
}

/// Has the daemon send what this landing has waited for so far. Only a verb process does so: a
/// landing that runs in the daemon belongs to a fleet machine, which can always send records.
pub(crate) fn send_before_landing() {
    if let Some(activity) = current()
        && let Some(keeper) = activity.keeper.get()
    {
        keeper.send_waits(&activity);
    }
}

fn timed(cause: &str) -> Option<&'static str> {
    const CAUSES: &[&str] = &[
        "hub",
        "cores",
        "shared-build",
        "build-outputs",
        "build-slot",
        "outputs-in-use",
        "tree-copy",
        "tree-cleanup",
        "listing",
        EXPRESS_COMMAND,
        STEP,
        INTERRUPTED,
    ];
    let mut causes = CAUSES.iter().chain(BETWEEN_PASSES).copied();
    causes.find(|name| *name == cause)
}

/// The portion of a wait that was innermost, with its admission reason or build owner.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WaitInterval {
    pub started: Timestamp,
    pub at: Timestamp,
    pub what: String,
}

impl Tally {
    /// Charges the time since the last change to the innermost non-building wait in `waits`,
    /// which are about to change, or with no wait at all to the uncovered `step`. A gate lists its
    /// families while it builds what they need, and that build has a record of its own, so its
    /// time is not charged to the listing around it.
    pub(in crate::steps) fn charge(&mut self, waits: &[Wait], step: Option<&str>, now: Timestamp) {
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
            let cause = step_cause(step);
            *self.by.entry(Cow::Borrowed(cause)).or_default() += seconds;
            self.charge_interval(cause, step, since, now);
        }
        self.since = Some(now);
    }

    /// A status update or a checkpoint can split a wait. Join touching intervals
    /// with the same reason. The time between polls can belong to another operation.
    pub(super) fn charge_interval(
        &mut self,
        cause: &str,
        what: &str,
        started: Timestamp,
        at: Timestamp,
    ) {
        let Some(cause) = timed(cause) else { return };
        let intervals = self.intervals.entry(cause).or_default();
        if at <= started {
            return;
        }
        if let Some(last) = intervals.last_mut()
            && last.at == started
            && last.what == what
        {
            last.at = at;
        } else {
            intervals.push(WaitInterval {
                started,
                at,
                what: what.to_owned(),
            });
        }
    }
}

impl Activity {
    /// A landing reply can be written before the host finishes the verb. Leave the
    /// intervals in the tally for the host's records.
    pub(crate) fn wait_intervals(&self) -> Intervals {
        let mut state = lock(&self.state);
        state.charge_waits(self.clock.now());
        state.waited.intervals.clone()
    }

    /// What a landing has waited for up to now, when it is about to tell the hub that it landed.
    /// Its later waits are counted from here, so none is recorded twice.
    pub(crate) fn waits_before_landing(&self) -> Option<super::FinishedVerb> {
        let super::Kind::Verb(verb) = &self.kind else {
            return None;
        };
        let waits = super::snapshot(self, &mut lock(&self.state), verb);
        Some(super::FinishedVerb {
            goes_on: true,
            ..waits
        })
    }

    /// Save the open wait only up to this checkpoint. On restart the next report
    /// starts a fresh interval even when the verb still waits for the same thing.
    pub(crate) fn waits_so_far(&self, handle: &Handle) -> Vec<VerbWait> {
        let mut state = lock(&self.state);
        let now = self.clock.now();
        state.charge_waits(now);
        let checkpoint =
            matches!(&self.kind, super::Kind::Verb(verb) if verb == "land").then(|| VerbWait {
                handle: handle.to_string(),
                cause: CHECKPOINT.to_owned(),
                seconds: 0.0,
                intervals: serde_json::to_string(&now).ok(),
            });
        state
            .waited
            .by
            .iter()
            .map(|(cause, seconds)| VerbWait {
                handle: handle.to_string(),
                cause: cause.to_string(),
                seconds: *seconds,
                intervals: state
                    .waited
                    .intervals
                    .get(cause.as_ref())
                    .and_then(|intervals| serde_json::to_string(intervals).ok()),
            })
            .chain(checkpoint)
            .collect()
    }

    pub(crate) fn resume_waits(&self, by: Vec<VerbWait>, resume: LandingResume) {
        let mut state = lock(&self.state);
        let tally = &mut state.waited;
        let mut checkpoint = None;
        for row in by {
            if row.cause == CHECKPOINT {
                checkpoint = row.intervals.and_then(|s| serde_json::from_str(&s).ok());
                continue;
            }
            let mut undated = row.seconds;
            if let Some(cause) = timed(&row.cause) {
                let intervals: Vec<WaitInterval> = row
                    .intervals
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or_default();
                for wait in &intervals {
                    let seconds = wait.at.seconds_since(wait.started);
                    tally.details.charge(cause, &wait.what, seconds);
                    undated -= seconds;
                }
                tally.intervals.insert(cause, intervals);
            }
            if undated >= 0.0005 {
                tally
                    .details
                    .charge(&row.cause, "before daemon restart", undated);
            }
            *tally.by.entry(row.cause.into()).or_default() += row.seconds;
        }
        // Restore older gaps first. Otherwise the saved intervals replace this new gap.
        let now = self.clock.now();
        if let Some(saved) = checkpoint.filter(|saved| *saved < now) {
            *tally.by.entry(INTERRUPTED.into()).or_default() += now.seconds_since(saved);
            tally.charge_interval(INTERRUPTED, resume.description(), saved, now);
        }
    }
}

#[derive(Default)]
pub(super) struct Details(BTreeMap<&'static str, BTreeMap<String, f64>>);

fn detailed(cause: &str) -> Option<&'static str> {
    const CAUSES: &[&str] = &[
        OTHER,
        "disk-space",
        "disk-reclaim",
        "cores",
        "outputs-in-use",
        "build-pack",
        "build-outputs",
        "lease-build",
        "shared-build",
        "listing",
    ];
    CAUSES.iter().copied().find(|name| *name == cause)
}

impl Details {
    pub(super) fn charge(&mut self, cause: &str, text: &str, seconds: f64) {
        let Some(cause) = detailed(cause) else {
            return;
        };
        if seconds > 0.0 {
            *self
                .0
                .entry(cause)
                .or_default()
                .entry(text.to_owned())
                .or_default() += seconds;
        }
    }

    pub(super) fn summaries(self) -> BTreeMap<&'static str, String> {
        self.0
            .into_iter()
            .map(|(cause, times)| {
                let mut texts: Vec<_> = times.into_iter().collect();
                texts.sort_by(|a, b| b.1.total_cmp(&a.1));
                let mut lines: Vec<_> = texts
                    .iter()
                    .take(5)
                    .map(|(what, seconds)| format!("{seconds:.0} s: {what}"))
                    .collect();
                if texts.len() > 5 {
                    let more = texts.len() - 5;
                    let rest: f64 = texts[5..].iter().map(|(_, seconds)| *seconds).sum();
                    if rest >= 0.5 {
                        lines.push(format!("{rest:.0} s: {more} other reasons"));
                    }
                }
                (cause, lines.join("; "))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ignite_core::fakes::FakeClock;
    use ignite_core::time::Timestamp;

    use super::LandingResume;
    use crate::steps::{Kind, Steps, Work, waiting};

    /// Core blockers and unrecognized waits keep separate explanations in the hub.
    #[test]
    fn a_wait_keeps_only_its_own_explanations_in_its_record() {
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
                "commands using the build directories in checkout before unpacking a cloud build pack: supervised command L-1 (`cargo`)",
                30.0,
            ),
        ] {
            let _waiting = waiting(what);
            clock.advance(seconds);
        }
        let cores = crate::steps::waiting_for_cores("2 cores");
        cores.update_with_reason(
            "2 cores",
            None,
            None,
            Some("machine memory pressure".into()),
        );
        clock.advance(10.0);
        drop(cores);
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
                (
                    "test:build-pack".to_owned(),
                    30.0,
                    Some(
                        "30 s: commands using the build directories in checkout before unpacking \
                         a cloud build pack: supervised command L-1 (`cargo`)"
                            .to_owned()
                    )
                ),
                (
                    "test:cores".to_owned(),
                    10.0,
                    Some("10 s: machine memory pressure".to_owned())
                ),
                (
                    "test:other".to_owned(),
                    82.0,
                    Some("80 s: something new; 2 s: a short thing".to_owned())
                ),
            ]
        );
    }

    /// The run that verifies a staging failure for a landing is its own verb on its own thread,
    /// in the landing's class. Its slot wait is in its record alone, and the landing's record
    /// says it waited for that run's answer.
    #[test]
    fn a_verification_runs_slot_wait_and_the_landing_it_blocks_are_recorded_apart() {
        use ignite_core::fakes::FakeHub;
        use ignite_core::ids::MachineId;
        use ignite_core::protocol::Class;

        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let steps = Steps::new(clock.clone());
        let hub = Arc::new(FakeHub::default());
        let cache = crate::cache::ResultCache::new(
            ignite_store::local::open_in_memory().unwrap(),
            hub.clone(),
            MachineId::new("machine").unwrap(),
            clock.clone(),
        );
        let [land, test] = ["land", "test"].map(|verb| {
            let class = Some(Class::Land);
            let work = Work {
                class,
                ..Work::default()
            };
            steps.begin(Kind::Verb(verb.to_owned()), work)
        });
        let entered = land.enter();
        let answer = waiting("the fleet's answer about unit:lock on staging (Tverify)");
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let _test = test.enter();
                let _slot = waiting("a build slot for tree-2 before building tests");
                clock.advance(30.0);
            });
        });
        clock.advance(20.0);
        drop(answer);
        drop(entered);
        cache.record_waits_and_disk(&land.test_snapshot(), "version");
        cache.record_waits_and_disk(&test.test_snapshot(), "version");

        let waits: Vec<_> = hub
            .stored_records()
            .into_iter()
            .map(|row| (row.family.unwrap(), row.class, row.wall_s))
            .collect();
        assert_eq!(
            waits,
            [
                ("land:verification".to_owned(), Class::Land, 50.0),
                ("test:build-slot".to_owned(), Class::Land, 30.0),
            ]
        );
    }

    #[test]
    fn hub_waits_over_15s_and_listing_waits_over_a_minute_are_recorded() {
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
                let _h = waiting("the hub for POST /results/lookup");
                clock.advance(hub_s);
            }
            {
                let _l = waiting("listing check families");
                {
                    let _f = crate::steps::listing_family("rust");
                    clock.advance(list_s - 5.0);
                }
                clock.advance(5.0);
            }
            // A read that gives up returns early, past the end of its wait.
            let _ = (|| -> Option<()> {
                let _h = waiting("the hub for check history (unit)");
                clock.advance(hub_s);
                None?;
                unreachable!()
            })();
            drop(entered);
            cache.record_waits_and_disk(&verb.test_snapshot(), "version");
        };
        run_land(7.0, 45.0);
        assert!(hub.stored_records().iter().all(|r| r.verb != "wait"));
        run_land(10.0, 75.0);
        let waits: Vec<_> = hub
            .stored_records()
            .into_iter()
            .filter(|r| r.verb == "wait")
            .map(|r| (r.family.unwrap(), r.at.millis(), r.wall_s, r.waiting_for))
            .collect();
        assert_eq!(
            waits,
            [
                (
                    "land:hub".to_owned(),
                    69_000,
                    10.0,
                    Some("the hub for POST /results/lookup".to_owned()),
                ),
                (
                    "land:hub".to_owned(),
                    154_000,
                    10.0,
                    Some("the hub for check history (unit)".to_owned()),
                ),
                (
                    "land:listing".to_owned(),
                    139_000,
                    70.0,
                    Some("70 s: rust".to_owned())
                ),
                (
                    "land:listing".to_owned(),
                    144_000,
                    5.0,
                    Some("5 s: listing check families".to_owned())
                )
            ]
        );
    }

    /// A landing waits 5 minutes for a protected one and asks the hub every 10 seconds whether it
    /// has ended. It was recorded as one total dated at the end of the landing, and as 30 waits for
    /// the hub.
    #[test]
    fn a_wait_between_passes_is_one_dated_record_that_holds_its_own_questions_to_the_hub() {
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let land = Steps::new(clock.clone()).begin(Kind::Verb("land".into()), Work::default());
        let entered = land.enter();
        let ask = || {
            let _hub = super::waiting_for_hub("the hub for POST /landing-protection");
            clock.advance(1.0);
        };
        ask();
        let protected = "the protected landing of t.lock, which this change conflicts with, to end";
        let guard = waiting(protected);
        for _ in 0..30 {
            clock.advance(9.0);
            ask();
        }
        drop(guard);
        // Each try for a landing tree ends the wait for a moment.
        for _ in 0..4 {
            let guard = waiting("a free landing tree");
            clock.advance(15.0);
            drop(guard);
            clock.advance(0.1);
        }
        drop(entered);
        let waits = land.test_snapshot().intervals;
        let spans = |cause: &str| {
            let waits = waits.get(cause).into_iter().flatten();
            waits
                .map(|w| (w.started.millis(), w.at.millis()))
                .collect::<Vec<_>>()
        };
        assert_eq!(spans("hub"), [(0, 1_000)]);
        assert_eq!(spans("protected-landing"), [(1_000, 301_000)]);
        assert_eq!(
            spans("landing-tree"),
            [
                (301_000, 316_000),
                (316_100, 331_100),
                (331_200, 346_200),
                (346_300, 361_300)
            ]
        );
    }

    /// A landing whose every pass compiles for minutes while it lists its families. The compile
    /// was recorded as minutes of `land:listing` in each pass, though listing took seconds.
    #[test]
    fn a_build_that_a_listing_needs_is_not_recorded_as_listing_in_any_pass() {
        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let land = Steps::new(clock.clone()).begin(Kind::Verb("land".into()), Work::default());
        let listing = "listing check families".to_owned();
        let report = |waits: &[String], seconds: f64| {
            land.report(None, waits, None, None);
            clock.advance(seconds);
        };
        for _pass in 0..3 {
            report(std::slice::from_ref(&listing), 4.0);
            let building = "building tests in tree-01".to_owned();
            report(&[listing.clone(), building.clone()], 100.0);
            {
                let _entered = land.enter();
                let _cores = crate::steps::waiting_for_cores("4 cores");
                clock.advance(5.0);
            }
            // Another family's list command starts while the build runs.
            report(&[building, listing.clone()], 68.0);
            report(std::slice::from_ref(&listing), 2.0);
            report(&[], 30.0);
        }
        assert_eq!(land.waited_for("listing"), Some(18.0));
        assert_eq!(land.waited_for("cores"), Some(15.0));
        // Under a minute of listing in the whole landing, so it has no `land:listing` record.
        assert_eq!(land.test_snapshot().by, [("cores".into(), 15.0)]);
    }

    #[test]
    fn an_interrupted_request_keeps_only_the_intervals_seen_by_each_daemon() {
        use ignite_core::fakes::FakeHub;
        use ignite_core::ids::{Handle, MachineId};
        use ignite_store::local::verb_waits;

        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let db = ignite_store::local::open_in_memory().unwrap();
        let handle = Handle::new("L-1").unwrap();
        let begin = || Steps::new(clock.clone()).begin(Kind::Verb("land".into()), Work::default());
        let label = "the hub for GET /checks/stats";
        {
            let first = begin();
            let _entered = first.enter();
            let _waiting = waiting(label);
            for _ in 0..2 {
                clock.advance(15.0);
                verb_waits::set(&db, &first.waits_so_far(&handle)).unwrap();
            }
        }
        clock.advance(3600.0);
        let second = begin();
        second.resume_waits(
            verb_waits::get(&db, handle.as_str()).unwrap(),
            LandingResume::Continued,
        );
        {
            let _entered = second.enter();
            let _waiting = waiting(label);
            clock.advance(5.0);
        }
        clock.advance(60.0);
        let hub = Arc::new(FakeHub::default());
        let cache = crate::cache::ResultCache::new(
            db,
            hub.clone(),
            MachineId::new("cloud-machine").unwrap(),
            clock,
        );
        cache.record_waits_and_disk(&second.test_snapshot(), "version");
        let waits: Vec<_> = hub
            .stored_records()
            .into_iter()
            .map(|r| (r.at.millis(), r.wall_s, r.waiting_for))
            .collect();
        // The records of one cause are sent together, in the order of the cause names.
        assert_eq!(
            waits,
            [
                (30_000, 30.0, Some(label.into())),
                (3_635_000, 5.0, Some(label.into())),
                (
                    3_630_000,
                    3600.0,
                    Some(
                        "3600 s: the same landing process continued across the daemon restart"
                            .into()
                    )
                ),
            ]
        );
    }

    #[test]
    fn core_waits_end_before_work_and_survive_repeated_checkpoints_once() {
        use crate::steps::waiting_for_cores;
        use ignite_core::fakes::FakeHub;
        use ignite_core::ids::{Handle, MachineId};
        use ignite_store::local::verb_waits;

        let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
        let db = ignite_store::local::open_in_memory().unwrap();
        let handle = Handle::new("L-1").unwrap();
        let begin = || Steps::new(clock.clone()).begin(Kind::Verb("land".into()), Work::default());
        let first = begin();
        {
            let _entered = first.enter();
            let cores = waiting_for_cores("4 cores");
            cores.update_with_reason("4 cores", None, None, Some("shared pool full".into()));
            clock.advance(2.0);
            verb_waits::set(&db, &first.waits_so_far(&handle)).unwrap();
            clock.advance(3.0);
        }
        clock.advance(60.0);
        verb_waits::set(&db, &first.waits_so_far(&handle)).unwrap();
        drop(first);
        clock.advance(120.0);

        let second = begin();
        second.resume_waits(
            verb_waits::get(&db, handle.as_str()).unwrap(),
            LandingResume::Continued,
        );
        {
            let _entered = second.enter();
            let cores = waiting_for_cores("4 cores");
            cores.update_with_reason("4 cores", None, None, Some("shared pool full".into()));
            clock.advance(4.0);
            cores.update_with_reason("4 cores", None, None, Some("returning cores".into()));
            clock.advance(3.0);
            verb_waits::set(&db, &second.waits_so_far(&handle)).unwrap();
        }
        clock.advance(30.0);
        let finished = second.test_snapshot();
        // The last checkpoint was at 65 s and the second daemon took over at 185 s.
        assert_eq!(
            finished.by,
            [("cores".into(), 12.0), ("interrupted".into(), 120.0)]
        );
        assert_eq!(
            finished.details["cores"],
            "9 s: shared pool full; 3 s: returning cores"
        );
        let hub = Arc::new(FakeHub::default());
        let cache = crate::cache::ResultCache::new(
            db,
            hub.clone(),
            MachineId::new("cloud-machine").unwrap(),
            clock,
        );
        cache.record_waits_and_disk(&finished, "version");
        let waits: Vec<_> = hub
            .stored_records()
            .into_iter()
            .filter(|r| r.family.as_deref() != Some("land:interrupted"))
            .map(|r| {
                assert_eq!(r.family.as_deref(), Some("land:cores"));
                (r.at.millis(), r.wall_s, r.waiting_for.unwrap())
            })
            .collect();
        assert_eq!(
            waits,
            [
                (5_000, 5.0, "5 s: shared pool full".into()),
                (189_000, 4.0, "4 s: shared pool full".into()),
                (192_000, 3.0, "3 s: returning cores".into()),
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
            (
                "a deferred build waits for test L-1 (unit) before cleaning build outputs in tree-04",
                "tree-cleanup",
            ),
            ("checkout or disk cleanup in tree-04 to end", "tree-cleanup"),
            ("a build slot for tree-04", "build-slot"),
            (
                "disk reclaim: 4.1 GB more in tree-04, with 1.8 GB free",
                "disk-reclaim",
            ),
            (
                "checks using a cloud build pack's outside output before cleaning build outputs in tree-04",
                "tree-cleanup",
            ),
            (
                "disk space: 20.0 GB free, under the 30.0 GB tests may need (half the tree ceiling) plus 0.0 GB that running builds may still write",
                "disk-space",
            ),
            (
                "the landing-2 lease, which another landing holds",
                "landing-tree",
            ),
            ("a free landing tree", "landing-tree"),
            (
                "the landing of t.lock to run the same check at 0123456",
                "comparison",
            ),
            (
                "the staging lease: it is the turn of t.9, which has lost 2 passes",
                "landing-turn",
            ),
            (
                "the protected landing of t.lock, which this change conflicts with, to end",
                "protected-landing",
            ),
            (
                "the release queue, in which it is the turn of t.lock",
                "release-queue",
            ),
            ("land-1 to release the idle job lock", "lock"),
            (
                "the fleet's answer about unit:lock on staging (Tverify), for up to 30 minutes",
                "verification",
            ),
            (
                "commands using the build directories in checkout before unpacking a cloud build pack: supervised command L-1 (`cargo`)",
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
            assert_eq!(super::super::cause(what, false), expected, "{what}");
        }
        assert_eq!(super::super::cause("anything", true), "cores");
    }
}
