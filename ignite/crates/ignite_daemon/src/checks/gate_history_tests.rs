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
        let check: CheckName = format!("unit:{at:02}").parse().unwrap();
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
        self.clock.advance(30.0);
        Err(Error::Unreachable("timed out".into()))
    }
}

/// Reads `unit`, which lists as many checks as its record has, twice in one `land` verb, as a gate's two planning passes do, and returns what
/// each read gave and the seconds the verb recorded as waiting for the hub.
fn two_passes(history: &Paged) -> ([BTreeMap<String, Arc<CheckStatsReply>>; 2], Option<f64>) {
    let gate = GateHistory::default();
    let steps = Steps::new(history.clock.clone());
    let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let _entered = land.enter();
    let read = || {
        let families = [("unit", history.pages)].into_iter();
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
    // The listing named one check, so nothing said that the record had nine pages.
    let gate = GateHistory::default();
    let clock = history.clock.as_ref();
    let read = gate.scoring_stats(&history, clock, [("unit", 1)].into_iter(), &[], &[]);
    assert!(read.is_empty());
    assert_eq!(*history.asked.lock().unwrap(), [30, 30, 30, 30, 20]);
}

/// Forty pages of 4 seconds need 160, and the gate has 120. The first page may be slow because
/// it opens the connection, so the second decides, and the next pass does not ask again.
#[test]
fn a_record_that_cannot_be_whole_in_time_is_given_up_after_two_pages() {
    let history = Paged {
        pages: 40,
        ..Paged::new(4.0)
    };
    let ([first, second], waited) = two_passes(&history);
    assert!(first.is_empty() && second.is_empty());
    assert_eq!(history.asked.lock().unwrap().len(), 2);
    assert_eq!(waited, Some(8.0));

    // The same record is read whole when its pages come fast enough.
    let fast = Paged {
        pages: 40,
        ..Paged::new(2.0)
    };
    let ([first, _], waited) = two_passes(&fast);
    assert_eq!(first["unit"].checks.len(), 40);
    assert_eq!(waited, Some(80.0));
}

#[test]
fn a_product_fix_timeout_remains_an_error_without_a_second_wait() {
    let history = Paged::new(1.0);
    let gate = GateHistory::default();
    for _ in 0..2 {
        assert!(
            gate.product_fixes(&history, history.clock.as_ref())
                .is_err()
        );
    }
    assert_eq!(history.clock.now(), Timestamp::EPOCH.plus_seconds(30.0));
}

#[test]
fn a_failed_page_spends_its_timeout_once_per_family_and_area_set() {
    let history = Paged::new(31.0);
    let gate = GateHistory::default();
    for areas in [vec!["a", "b"], vec!["b", "a"], vec!["c"]] {
        let areas = areas.into_iter().map(String::from).collect::<Vec<_>>();
        let scored = gate.scoring_stats(
            &history,
            history.clock.as_ref(),
            [("unit", 1)].into_iter(),
            &areas,
            &[],
        );
        assert!(scored.is_empty());
    }
    assert_eq!(*history.asked.lock().unwrap(), [30, 30]);
    let ([first, second], waited) = two_passes(&history);
    assert!(first.is_empty() && second.is_empty());
    assert_eq!(waited, Some(30.0));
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

struct CountingHistory {
    clock: Arc<FakeClock>,
    pages: usize,
    stats_calls: Mutex<Vec<(String, Vec<String>)>>,
    fix_calls: Mutex<usize>,
    fail_once: Mutex<BTreeSet<String>>,
}

impl CountingHistory {
    fn new(pages: usize) -> Self {
        Self {
            clock: Arc::new(FakeClock::new(Timestamp::from_millis(0))),
            pages,
            stats_calls: Mutex::default(),
            fix_calls: Mutex::default(),
            fail_once: Mutex::default(),
        }
    }

    fn stats_call_count(&self) -> usize {
        self.stats_calls.lock().unwrap().len()
    }

    fn fix_call_count(&self) -> usize {
        *self.fix_calls.lock().unwrap()
    }
}

impl CheckHistory for CountingHistory {
    fn stats(&self, _family: &str) -> Result<CheckStatsReply> {
        unreachable!("a gate reads by its deadline")
    }

    fn stats_by(
        &self,
        family: &str,
        areas: &[String],
        deadline: Deadline<'_>,
    ) -> Result<CheckStatsReply> {
        if self.fail_once.lock().unwrap().remove(family) {
            self.stats_calls
                .lock()
                .unwrap()
                .push((family.to_owned(), areas.to_vec()));
            return Err(Error::Unreachable("transient failure".to_owned()));
        }
        read_by(family, areas, deadline, |path, _timeout| {
            self.stats_calls
                .lock()
                .unwrap()
                .push((family.to_owned(), areas.to_vec()));
            let at = path
                .split_once(&format!("&after={family}%3A"))
                .map_or(0, |(_, after)| after.parse::<usize>().unwrap() + 1);
            let check: CheckName = format!("{family}:{at}").parse().unwrap();
            let area_rows = areas
                .iter()
                .map(|area| ignite_core::protocol::hub::AreaStats {
                    area: area.clone(),
                    runs: 10,
                    failures: 1,
                })
                .collect();
            Ok(CheckStatsPage {
                next_after: (at + 1 < self.pages).then(|| check.clone()),
                reply: CheckStatsReply {
                    family: family.to_owned(),
                    family_rate: 0.1,
                    runs: Some(10),
                    checks: vec![CheckStats {
                        last_result: None,
                        check,
                        family: family.into(),
                        state: CheckState::On,
                        areas: area_rows,
                        median_cost: Some(1.0),
                        unit: "seconds".into(),
                    }],
                    startup_billions: None,
                    startup_cpu_s: None,
                },
            })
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
        *self.fix_calls.lock().unwrap() += 1;
        Ok(Vec::new())
    }
}

#[test]
fn two_passes_with_same_areas_in_different_order_reuse_record_and_fixes() {
    let history = CountingHistory::new(4);
    let gate = GateHistory::default();

    let fixes1 = gate
        .product_fixes(&history, history.clock.as_ref())
        .unwrap();
    let pass1 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1)].into_iter(),
        &["b".into(), "a".into(), "a".into()],
        &[],
    );
    assert_eq!(history.fix_call_count(), 1);
    assert_eq!(history.stats_call_count(), 4);

    let fixes2 = gate
        .product_fixes(&history, history.clock.as_ref())
        .unwrap();
    let pass2 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1)].into_iter(),
        &["a".into(), "b".into()],
        &[],
    );
    assert_eq!(history.fix_call_count(), 1);
    assert_eq!(history.stats_call_count(), 4);
    assert_eq!(fixes1, fixes2);
    assert_eq!(pass1, pass2);
}

#[test]
fn new_area_fetches_new_record_instead_of_reusing_old_area() {
    let history = CountingHistory::new(2);
    let gate = GateHistory::default();

    let pass1 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1)].into_iter(),
        &["a".into()],
        &[],
    );
    assert_eq!(history.stats_call_count(), 2);
    assert_eq!(pass1["unit"].checks[0].areas.len(), 1);

    let pass2 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1)].into_iter(),
        &["a".into(), "b".into()],
        &[],
    );
    assert_eq!(history.stats_call_count(), 4);
    assert_eq!(pass2["unit"].checks[0].areas.len(), 2);
}

#[test]
fn missing_row_is_retried_when_budget_remains_and_not_cached_as_empty() {
    let history = CountingHistory::new(1);
    history.fail_once.lock().unwrap().insert("missing".into());
    let gate = GateHistory::default();

    let pass1 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1), ("missing", 1)].into_iter(),
        &["a".into()],
        &[],
    );
    assert!(pass1.contains_key("unit"));
    assert!(!pass1.contains_key("missing"));
    assert_eq!(history.stats_call_count(), 2);

    let pass2 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1), ("missing", 1)].into_iter(),
        &["a".into()],
        &[],
    );
    assert!(pass2.contains_key("unit"));
    assert!(pass2.contains_key("missing"));
    // Only `missing` was requested on pass 2; `unit` was reused.
    assert_eq!(history.stats_call_count(), 3);
}

#[test]
fn different_catches_reapply_without_refetching_history() {
    let history = CountingHistory::new(1);
    let gate = GateHistory::default();
    let areas = vec!["a".to_owned()];

    let pass1 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1)].into_iter(),
        &areas,
        &[],
    );
    assert!(pass1["unit"].family_rate.abs() < f64::EPSILON);
    assert_eq!(history.stats_call_count(), 1);

    let catches = vec![ProductCatch {
        check: "unit:0".parse().unwrap(),
        ticket: "T1234".parse().unwrap(),
        at: Timestamp::from_millis(0),
        areas: vec!["a".to_owned()],
    }];
    let pass2 = gate.scoring_stats(
        &history,
        history.clock.as_ref(),
        [("unit", 1)].into_iter(),
        &areas,
        &catches,
    );
    assert!(pass2["unit"].family_rate > 0.0);
    assert_eq!(pass2["unit"].checks[0].areas[0].failures, 1);
    assert_eq!(history.stats_call_count(), 1);
}
