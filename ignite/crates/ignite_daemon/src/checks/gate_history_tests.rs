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

/// A repair runs two families. One fails. In the second replay the supervisor
/// interrupts the other command during its last check.
struct Repair {
    script: Arc<dyn ignite_core::traits::Launcher>,
    commands: Mutex<Vec<Vec<String>>>,
    first: AtomicBool,
    interrupted: bool,
    digest: Mutex<String>,
}

impl Repair {
    fn new(script: Arc<dyn ignite_core::traits::Launcher>, interrupted: bool) -> Self {
        Self {
            script,
            commands: Mutex::default(),
            first: AtomicBool::new(true),
            interrupted,
            digest: Mutex::new("original".into()),
        }
    }

    fn calls(&self) -> Vec<Vec<String>> {
        std::mem::take(&mut *self.commands.lock().unwrap())
    }
}

fn ran(commands: &[Vec<String>]) -> BTreeSet<String> {
    commands
        .iter()
        .filter(|a| a[0] == "runner")
        .flat_map(|a| a[1..].iter().cloned())
        .collect()
}

impl ignite_core::traits::Launcher for Repair {
    // No other work is waiting for the cores, so both commands can finish
    // during the gate's diagnostic interval even if the peer reports first.
    fn cores_wanted(&self) -> bool {
        false
    }

    fn run(&self, spec: &ignite_core::traits::CommandSpec) -> ignite_core::traits::RunResult {
        use std::fs;
        let mut result = self.script.run(spec);
        let args = &spec.args;
        self.commands.lock().unwrap().push(args.clone());
        if args[0] == "lister" && args[1] == "author" {
            let text = fs::read_to_string(&result.output).unwrap();
            fs::write(
                &result.output,
                text.replace("original", &self.digest.lock().unwrap()),
            )
            .unwrap();
        }
        if args[0] != "runner" || !self.first.load(Ordering::SeqCst) {
            return result;
        }
        let (_, path) = spec
            .env
            .iter()
            .find(|(key, _)| key == crate::checks::adapters::RESULTS_ENV)
            .unwrap();
        if args[1] == "peer:case" {
            fs::write(
                path,
                r#"{"check":"peer:case","outcome":"fail","recorded":true}"#,
            )
            .unwrap();
        } else if self.interrupted {
            // A failure before the last line must not make that line final.
            fs::write(
                path,
                r#"{"check":"play:red/stable","outcome":"pass"}
{"check":"play:red/drawn","outcome":"fail"}
{"check":"play:blue/export","outcome":"pass"}
{"check":"play:blue/last","outcome":"pass"}"#,
            )
            .unwrap();
            result.exit = None;
            let ended = crate::supervise::ResultFile {
                exit: None,
                output: result.output.clone(),
                usage: result.usage,
                hung: false,
            };
            fs::write(
                result.output.with_file_name("result.json"),
                serde_json::to_vec(&ended).unwrap(),
            )
            .unwrap();
        }
        result
    }
}

const PLAY_MANIFEST: &str = r#"
[family.play]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister {stage}"
list_groups = ["groups", '{"groups":["red","blue","green"],"reserved":[]}']
run = "runner {checks}"
inputs = ["src/a.py"]
digest_inputs = ["game_rules/tests/entering.rs", "data/core.json"]

[family.peer]
kind = "regression"
adapter = "jsonl"
platforms = "any"
list = "lister peer"
run = "runner {checks}"
inputs = ["src"]
"#;
const PLAY_LISTING: &str = r#"{"check":"peer:case"}
{"check":"play:red/stable","digest":"fixed"}
{"check":"play:red/drawn","digest":"draw","inputs":["data/core.json"]}
{"check":"play:blue/export","digest":"original"}
{"check":"play:blue/last","digest":"last"}"#;

#[test]
fn a_stopped_train_gate_reuses_completed_checks_and_lists_only_their_groups() {
    use crate::checks::{RunOptions, tests::tip_test_world};
    use ignite_core::ids::{Oid, TicketId, TreeId};
    use ignite_core::protocol::hub::{RunStage, TrainGate};
    use ignite_core::protocol::{Class, Outcome};

    let tree = TreeId::new("tree-01").unwrap();
    let ticket = TicketId::new("tk.7").unwrap();
    let options = RunOptions {
        verb: "land".into(),
        stage: RunStage::Gate,
        class: Class::Land,
        rerun: false,
        ticket: Some(ticket.clone()),
        session: None,
        reserve: None,
    };
    for interrupted in [false, true] {
        let (mut ctx, checks, git, hub, _) =
            tip_test_world(PLAY_MANIFEST, &["src/peer.py"], PLAY_LISTING);
        ctx.config.candidate.enabled = true;
        ctx.config.train.enabled = true;
        ctx.config.gate.zero_extra_builds = true;
        ctx.config.gate.stream_fail_fast = true;
        let adapter = Arc::new(Repair::new(ctx.launcher.clone(), interrupted));
        ctx.launcher = adapter.clone();
        let set =
            |path: &str, digit: &str| git.set_object(path, Oid::new(digit.repeat(40)).unwrap());
        set("src/a.py", "a");
        set("data", "b");
        set("data/core.json", "b");
        set("game_rules/tests/entering.rs", "c");
        git.set_tree_id(&ctx.repo, "before");
        let failed = [
            "peer:case",
            "play:red/stable",
            "play:red/drawn",
            "play:blue/export",
            "play:blue/last",
        ];
        hub.set_train_gate(
            ticket.clone(),
            TrainGate {
                failed: failed.iter().map(|n| CheckName::new(*n).unwrap()).collect(),
                witnesses: vec![],
                conflicts: vec!["src/peer.py".into()],
            },
        );
        let first = checks.gate(&ctx, &tree, &options);
        assert_eq!(first.run.count(Outcome::Fail), 1, "{first:?}");
        assert_eq!(
            first.run.count(Outcome::Pass),
            if interrupted { 0 } else { 4 },
            "{:?}",
            first.run.failures
        );
        adapter.first.store(false, Ordering::SeqCst);
        if interrupted {
            std::fs::remove_file(ctx.repo.join("result.json")).unwrap();
        }
        let listed = |args: &Vec<String>| args[0] == "lister" && args[1] == "author";
        let initial = adapter.calls();
        let list = initial.iter().find(|args| listed(args)).unwrap();
        assert_eq!(list[2..], ["red", "blue"]);
        let retry = || {
            let gate = checks.gate(&ctx, &tree, &options);
            assert!(gate.run.passed(), "{gate:?}");
            assert_eq!(gate.run.count(Outcome::Pass), failed.len());
            adapter.calls()
        };

        // Repair only the peer. The completed batch needs no list or run.
        git.set_tree_id(&ctx.repo, "repaired");
        set("src", "d");
        let next = retry();
        assert!(!next.iter().any(listed), "{next:?}");
        let mut expected = BTreeSet::from(["peer:case".to_owned()]);
        if interrupted {
            expected.insert("play:red/drawn".into());
            expected.insert("play:blue/last".into());
        }
        assert_eq!(ran(&next), expected);

        // Rebuilding the scenario generator requires fresh discovery. Only a
        // changed export or harness digest invalidates its verdict.
        for (id, digest) in [("1", "scenario"), ("2", "harness")] {
            git.set_tree_id(&ctx.repo, digest);
            set("game_rules/tests/entering.rs", id);
            *adapter.digest.lock().unwrap() = digest.into();
            let next = retry();
            assert!(next.contains(list));
            assert_eq!(ran(&next), BTreeSet::from(["play:blue/export".into()]));
        }
        git.set_tree_id(&ctx.repo, "card");
        set("data", "e");
        set("data/core.json", "e");
        assert_eq!(ran(&retry()), BTreeSet::from(["play:red/drawn".into()]));
        git.set_tree_id(&ctx.repo, "executable");
        set("src/a.py", "f");
        set("src", "e");
        assert_eq!(
            ran(&retry()),
            failed.iter().map(|n| (*n).to_owned()).collect()
        );
    }
}
