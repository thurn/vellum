//! Wait intervals and the longest reasons for each cause.

use std::collections::BTreeMap;

use ignite_core::time::Timestamp;
use ignite_store::local::rows::VerbWait;

use super::{Activity, Handle, OTHER, STEP, Tally, lock};

pub(crate) type Intervals = BTreeMap<&'static str, Vec<WaitInterval>>;

fn timed(cause: &str) -> Option<&'static str> {
    const CAUSES: &[&str] = &[
        "hub",
        "cores",
        "shared-build",
        "build-outputs",
        "tree-copy",
        "tree-cleanup",
        STEP,
    ];
    CAUSES.iter().copied().find(|name| *name == cause)
}

/// The portion of a wait that was innermost, with its admission reason or build owner.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(crate) struct WaitInterval {
    pub started: Timestamp,
    pub at: Timestamp,
    pub what: String,
}

impl Tally {
    /// A status update or a checkpoint can split a wait. Join only touching intervals
    /// with the same reason, excluding work and daemon downtime.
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

    /// Save the open wait only up to this checkpoint. On restart the next report
    /// starts a fresh interval even when the verb still waits for the same thing.
    pub(crate) fn waits_so_far(&self, handle: &Handle) -> Vec<VerbWait> {
        let mut state = lock(&self.state);
        state.charge_waits(self.clock.now());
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
            .collect()
    }

    pub(crate) fn resume_waits(&self, by: Vec<VerbWait>) {
        let mut state = lock(&self.state);
        for row in by {
            let mut undated = row.seconds;
            if let Some(cause) = timed(&row.cause) {
                let intervals: Vec<WaitInterval> = row
                    .intervals
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or_default();
                for wait in &intervals {
                    let seconds = wait.at.seconds_since(wait.started);
                    state.waited.details.charge(cause, &wait.what, seconds);
                    undated -= seconds;
                }
                state.waited.intervals.insert(cause, intervals);
            }
            if undated >= 0.0005 {
                state
                    .waited
                    .details
                    .charge(&row.cause, "before daemon restart", undated);
            }
            *state.waited.by.entry(row.cause.into()).or_default() += row.seconds;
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
                "commands using the build directories in checkout before unpacking a cloud build pack",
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
                ("test:build-pack".to_owned(), 30.0, None),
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
                    154_000,
                    75.0,
                    Some("70 s: rust; 5 s: listing check families".to_owned())
                )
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
        second.resume_waits(verb_waits::get(&db, handle.as_str()).unwrap());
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
        assert_eq!(
            waits,
            [
                (30_000, 30.0, Some(label.into())),
                (3_635_000, 5.0, Some(label.into())),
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
        second.resume_waits(verb_waits::get(&db, handle.as_str()).unwrap());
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
        assert_eq!(finished.by, [("cores".into(), 12.0)]);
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
            assert_eq!(super::super::cause(what, false), expected, "{what}");
        }
        assert_eq!(super::super::cause("anything", true), "cores");
    }
}
