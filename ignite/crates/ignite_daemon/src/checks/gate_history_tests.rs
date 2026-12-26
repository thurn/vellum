use std::collections::BTreeSet;

use ignite_core::fakes::FakeClock;
use ignite_core::ids::CheckName;
use ignite_core::protocol::hub::{CheckFix, CheckState, CheckStats, CheckStatsPage};
use ignite_core::traits::{Error, Result};

use super::*;
use crate::checks::sources::read_by;
use crate::steps::{Kind, Steps, Work};

/// A record of one check to a page, each page taking `page_s` seconds of `clock`. It notes the
/// time each request was given.
struct Paged {
    clock: Arc<FakeClock>,
    page_s: f64,
    pages: usize,
    asked: Mutex<Vec<u64>>,
}

impl Paged {
    fn new(page_s: f64) -> Self {
        Self {
            clock: Arc::new(FakeClock::new(Timestamp::from_millis(0))),
            page_s,
            pages: 4,
            asked: Mutex::default(),
        }
    }

    fn page(&self, path: &str, timeout: Duration) -> Result<CheckStatsPage> {
        self.asked.lock().unwrap().push(timeout.as_secs());
        self.clock.advance(self.page_s.min(timeout.as_secs_f64()));
        if self.page_s > timeout.as_secs_f64() {
            return Err(Error::Unreachable("timed out".to_owned()));
        }
        let at = path
            .split_once("&after=unit%3A")
            .map_or(0, |(_, after)| after.parse::<usize>().unwrap() + 1);
        let check: CheckName = format!("unit:{at}").parse().unwrap();
        Ok(CheckStatsPage {
            next_after: (at + 1 < self.pages).then(|| check.clone()),
            reply: CheckStatsReply {
                family: "unit".to_owned(),
                family_rate: 0.5,
                runs: Some(10),
                checks: vec![CheckStats {
                    last_result: None,
                    check,
                    family: "unit".into(),
                    state: CheckState::On,
                    areas: Vec::new(),
                    median_cost: Some(1.0),
                    unit: "seconds".into(),
                }],
                startup_billions: None,
                startup_cpu_s: None,
            },
        })
    }
}

impl CheckHistory for Paged {
    fn stats(&self, _family: &str) -> Result<CheckStatsReply> {
        unreachable!("a gate reads by its deadline")
    }

    fn stats_by(
        &self,
        family: &str,
        areas: &[String],
        deadline: Deadline<'_>,
    ) -> Result<CheckStatsReply> {
        read_by(family, areas, deadline, |path, timeout| {
            self.page(path, timeout)
        })
    }

    fn states(&self, _: &BTreeSet<CheckName>) -> Result<BTreeMap<CheckName, CheckState>> {
        unreachable!()
    }

    fn build_report(&self, _: &str) -> Result<ignite_core::protocol::builds::BuildReport> {
        unreachable!()
    }

    fn fix_outcomes(&self, _: &str) -> Result<Vec<CheckFix>> {
        unreachable!()
    }

    fn product_fixes(&self) -> Result<Vec<CheckFix>> {
        unreachable!()
    }
}

/// Reads `unit` twice in one `land` verb, as a gate's two planning passes do, and returns what
/// each read gave and the seconds the verb recorded as waiting for the hub.
fn two_passes(history: &Paged) -> ([BTreeMap<String, Arc<CheckStatsReply>>; 2], Option<f64>) {
    let gate = GateHistory::default();
    let steps = Steps::new(history.clock.clone());
    let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = land.enter();
    let read = || {
        let families = ["unit"].into_iter();
        gate.scoring_stats(history, history.clock.as_ref(), families, &[], &[])
    };
    let passes = [read(), read()];
    (passes, land.waited_for("hub"))
}

#[test]
fn slow_pages_stop_when_the_gates_time_is_spent_and_give_no_partial_record() {
    let history = Paged {
        pages: 9,
        ..Paged::new(25.0)
    };
    let ([first, second], waited) = two_passes(&history);
    assert!(first.is_empty() && second.is_empty());
    assert_eq!(*history.asked.lock().unwrap(), [30, 30, 30, 30, 20]);
    assert_eq!(waited, Some(120.0));
}

#[test]
fn a_complete_record_is_scored_as_it_was_and_read_once() {
    let history = Paged::new(5.0);
    let ([first, second], waited) = two_passes(&history);
    let mut whole = read_by(
        "unit",
        &[],
        Deadline::after(history.clock.as_ref(), BUDGET),
        |path, timeout| history.page(path, timeout),
    )
    .unwrap();
    score::use_product_catches(&mut whole, &[], &[]);
    assert_eq!(*first["unit"], whole);
    assert_eq!(first, second);
    assert_eq!(history.asked.lock().unwrap().len(), 8);
    assert_eq!(waited, Some(20.0));
}
