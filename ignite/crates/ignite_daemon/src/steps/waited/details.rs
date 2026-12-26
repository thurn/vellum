//! The longest reasons for a wait, kept in the existing record for its cause.

use std::collections::BTreeMap;

use super::{OTHER, Wait};

#[derive(Default)]
pub(super) struct Details(BTreeMap<&'static str, BTreeMap<String, f64>>);

impl Details {
    pub(super) fn charge(&mut self, wait: &Wait, seconds: f64) {
        let (cause, text) = match wait.cause.as_ref() {
            OTHER => (OTHER, &wait.what),
            "disk-space" => ("disk-space", &wait.what),
            "hub" => ("hub", &wait.what),
            "cores" => {
                let Some(reason) = &wait.core_blocker else {
                    return;
                };
                ("cores", reason)
            }
            _ => return,
        };
        if seconds > 0.0 {
            *self
                .0
                .entry(cause)
                .or_default()
                .entry(text.clone())
                .or_default() += seconds;
        }
    }

    pub(super) fn summaries(self) -> BTreeMap<&'static str, String> {
        self.0
            .into_iter()
            .map(|(cause, times)| {
                let mut texts: Vec<_> = times.into_iter().collect();
                texts.sort_by(|a, b| b.1.total_cmp(&a.1));
                let lines: Vec<_> = texts
                    .into_iter()
                    .take(5)
                    .map(|(what, seconds)| format!("{seconds:.0} s: {what}"))
                    .collect();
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
}
