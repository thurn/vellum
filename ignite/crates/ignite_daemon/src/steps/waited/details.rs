//! The longest reasons for a wait, kept in the existing record for its cause.

use std::collections::BTreeMap;

use super::{OTHER, Wait};

#[derive(Default)]
pub(super) struct Details(BTreeMap<&'static str, BTreeMap<String, f64>>);

impl Details {
    pub(super) fn charge(&mut self, wait: &Wait, seconds: f64) {
        let (cause, text) = match wait.cause.as_ref() {
            OTHER => (OTHER, wait.what.as_str()),
            "disk-space" => ("disk-space", wait.what.as_str()),
            "hub" => ("hub", wait.what.as_str()),
            "cores" => ("cores", wait.core_blocker.as_deref().unwrap_or(&wait.what)),
            _ => return,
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

    pub(super) fn charge_resumed(&mut self, cause: &str, seconds: f64) {
        let key = match cause {
            OTHER => OTHER,
            "disk-space" => "disk-space",
            "hub" => "hub",
            "cores" => "cores",
            _ => return,
        };
        if seconds > 0.0 {
            *self
                .0
                .entry(key)
                .or_default()
                .entry("before daemon restart".to_owned())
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
                clock.advance(list_s);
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
            .map(|r| (r.family.unwrap(), r.wall_s, r.waiting_for))
            .collect();
        assert_eq!(
            waits,
            [
                (
                    "land:hub".to_owned(),
                    20.0,
                    Some(
                        "10 s: the hub for POST /results/lookup; \
                         10 s: the hub for check history (unit)"
                            .to_owned()
                    )
                ),
                ("land:listing".to_owned(), 75.0, None)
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
            assert_eq!(super::super::cause(what, false), expected, "{what}");
        }
        assert_eq!(super::super::cause("anything", true), "cores");
    }
}
