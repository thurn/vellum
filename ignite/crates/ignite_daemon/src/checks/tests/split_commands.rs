//! A check may only inherit the output and usage of a command that requested it.
use super::*;
use ignite_core::ids::RecordId;

fn split() -> World {
    split_with(MANIFEST)
}

fn split_with(source: &str) -> World {
    // A fixed argument leaves too little space for two checks, even on macOS.
    let manifest = source.replace(
        "runner {checks}",
        &format!("runner {} {{checks}}", "x".repeat(200_000)),
    );
    let w = world(&manifest, &[], FakeHistory::default());
    *w.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    for cpu_s in [4., 8., 16.] {
        w.launcher.runner_usage.lock().unwrap().push_back(Usage {
            cpu_s,
            wall_s: cpu_s / 2.,
            ..Usage::default()
        });
    }
    w
}

// The fake hub numbers records by arrival. A list or build can precede a run.
fn number(w: &World, cpu: f64) -> RecordId {
    let index = w
        .hub
        .stored_records()
        .iter()
        .position(|r| r.verb == "test" && r.cpu_s.to_bits() == cpu.to_bits())
        .unwrap();
    RecordId(u64::try_from(index).unwrap() + 1)
}

#[test]
fn the_first_failure_and_its_retry_pay_only_for_commands_that_named_the_test() {
    let w = split();
    w.launcher.script("unit:b", &[Some("fail"), Some("fail")]);
    let result = run(&w, &["unit:a", "unit:b"]);
    let stored = w.hub.stored_results();
    let a = stored
        .iter()
        .find(|r| r.key.check.as_str() == "unit:a")
        .unwrap();
    let b = stored
        .iter()
        .find(|r| r.key.check.as_str() == "unit:b")
        .unwrap();
    assert_eq!(a.record, number(&w, 4.));
    assert_eq!(a.cost.cpu_ms, 4000);
    assert_eq!(b.record, number(&w, 8.));
    assert_eq!(b.outcome, Outcome::Fail);
    let index = w
        .launcher
        .runs
        .lock()
        .unwrap()
        .iter()
        .position(|s| s.args.iter().any(|a| a == "unit:b"))
        .unwrap();
    assert!(
        b.output
            .as_deref()
            .unwrap()
            .ends_with(&format!("output-{index}.txt"))
    );
    assert_eq!(b.cost.cpu_ms, 24000);
    assert!((result.spent["unit"].seconds - 14.).abs() < f64::EPSILON);
}

#[test]
fn a_queued_command_cannot_borrow_a_number_from_the_previous_command() {
    let w = split();
    let hub = w.hub.clone();
    let count = AtomicU64::new(0);
    *w.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        hub.set_records_down(count.fetch_add(1, Ordering::Relaxed) > 0);
    }));
    let result = run(&w, &["unit:a", "unit:b"]);
    assert!(result.passed());
    assert!(result.records.contains(&(name("unit:a"), number(&w, 4.))));
    assert!(
        result
            .records
            .iter()
            .all(|(key, _)| key.as_str() != "unit:b")
    );
    let stored = w.hub.stored_results();
    assert_eq!(
        stored
            .iter()
            .find(|r| r.key.check.as_str() == "unit:b")
            .unwrap()
            .record,
        RecordId(0)
    );
}

#[test]
fn a_missing_report_is_retried_without_borrowing_a_siblings_output_or_charge() {
    let w = split();
    w.launcher.script("unit:b", &[None, Some("pass")]);
    let result = run(&w, &["unit:a", "unit:b"]);
    assert!(result.passed());
    let stored = w.hub.stored_results();
    let b = stored
        .iter()
        .find(|r| r.key.check.as_str() == "unit:b")
        .unwrap();
    assert_eq!(b.record, number(&w, 16.));
    assert_eq!(b.cost.cpu_ms, 24000);
}

struct SupervisorRefusal {
    script: Arc<ScriptLauncher>,
    output: PathBuf,
    refused: AtomicU64,
}

impl Launcher for SupervisorRefusal {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        if spec.args.iter().any(|arg| arg == "unit:b") {
            self.refused.fetch_add(1, Ordering::Relaxed);
            return RunResult {
                exit: None,
                output: self.output.clone(),
                usage: Usage::default(),
                hung: false,
            };
        }
        self.script.run(spec)
    }
}

#[test]
fn a_tip_keeps_earlier_passes_and_leaves_checks_pending_after_a_supervisor_refusal() {
    for written in [true, false] {
        let mut w = split();
        let output = w.dir.join("refused.log");
        if written {
            fs::write(
                &output,
                "the daemon refused it: its supervisor could not be started: No space left on device (os error 28)",
            )
            .unwrap();
        }
        let launcher = Arc::new(SupervisorRefusal {
            script: w.launcher.clone(),
            output,
            refused: AtomicU64::new(0),
        });
        w.ctx.launcher = launcher.clone();
        let opts = RunOptions {
            verb: "tip".to_owned(),
            class: Class::Tip,
            stage: RunStage::TipAfter,
            ..options(false)
        };
        let tree = TreeId::new("tree-01").unwrap();
        let names = [name("unit:a"), name("unit:b")];
        let run = w.checks.run(&w.ctx, &tree, &names, &opts);
        assert!(!run.passed());
        assert!(run.outcomes.is_empty(), "{run:?}");
        assert!(run.failures.is_empty(), "{run:?}");
        assert_eq!(launcher.refused.load(Ordering::Relaxed), 1);
        let saved = w.hub.stored_results();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].key.check, names[0]);
        assert_eq!(saved[0].outcome, Outcome::Pass);

        w.ctx.launcher = w.launcher.clone();
        let retry = w.checks.run(&w.ctx, &tree, &names, &opts);
        assert!(retry.passed(), "{retry:?}");
        assert_eq!(retry.from_cache, 1);
    }
}

#[test]
fn separate_first_failures_do_not_count_as_a_single_failed_command() {
    let w = split();
    for key in ["unit:a", "unit:b"] {
        w.launcher.script(key, &[Some("fail"), Some("pass")]);
    }
    run(&w, &["unit:a", "unit:b"]);
    let flaky = w.hub.flaky_reports();
    assert_eq!(flaky.len(), 2);
    assert_ne!(flaky[0].command, flaky[1].command);
    assert!(flaky.iter().all(|r| r.failed_in_command == 1));
}

#[test]
fn an_advisory_in_a_later_command_keeps_the_neighbor_cost_and_waits_for_new_proof() {
    let mut w =
        split_with(&MANIFEST.replace("[family.unit]", "[family.unit]\nharness_advisories=true"));
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.config.gate.family_shares = true;
    w.ctx.config.candidate.enabled = true;
    let mut opts = options(false);
    opts.class = Class::Tip;
    opts.stage = RunStage::TipBefore;
    w.launcher
        .script("unit:b", &[Some("harness"), Some("harness"), Some("pass")]);
    let invoke = || {
        w.checks.run(
            &w.ctx,
            &TreeId::new("tree-01").unwrap(),
            &[name("unit:a"), name("unit:b")],
            &opts,
        )
    };
    let first = invoke();
    assert_eq!(outcome(&first, "unit:a"), Outcome::Pass);
    assert_eq!(outcome(&first, "unit:b"), Outcome::Incomplete);
    assert_eq!(first.advisories.len(), 1);
    assert!(first.advisories.contains_key(&name("unit:b")));
    assert!((first.spent["unit"].seconds - 14.).abs() < f64::EPSILON);
    assert_ne!(number(&w, 8.), number(&w, 16.));
    let stored = w.hub.stored_results();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].key.check, name("unit:a"));
    assert_eq!(stored[0].record, number(&w, 4.));
    assert_eq!(stored[0].cost.cpu_ms, 4000);
    w.launcher.runner_usage.lock().unwrap().push_back(Usage {
        cpu_s: 3.,
        wall_s: 1.5,
        ..Usage::default()
    });
    let second = invoke();
    assert_eq!(second.from_cache, 1);
    assert_eq!(outcome(&second, "unit:b"), Outcome::Pass);
    assert!(second.advisories.is_empty());
    let stored = w.hub.stored_results();
    let b = stored
        .iter()
        .find(|r| r.key.check == name("unit:b"))
        .unwrap();
    assert_eq!(b.outcome, Outcome::Pass);
    assert_eq!(b.record, number(&w, 3.));
    assert_eq!(b.cost.cpu_ms, 3000);
}

/// The first landing ran 423 tests. After 272 passes and six failure reports a signal
/// stopped the command with 145 tests still to run. Its successor selected 428 tests.
#[test]
fn an_interrupted_nextest_gate_keeps_only_passes_on_unchanged_inputs() {
    let manifest = format!(
        "{MANIFEST}\nalways = true\n[family.rs.package_inputs]\nother = [\"data/core.json\"]\n"
    );
    let mut w = world(&manifest, &["src/a.py"], FakeHistory::default());
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.config.gate.stream_fail_fast = true;
    w.git.set_tree_id(&w.dir, "original");
    w.git
        .set_object("data/core.json", Oid::new("c".repeat(40)).unwrap());
    let tree = TreeId::new("tree-01").unwrap();
    let landing = RunOptions {
        verb: "land".into(),
        stage: RunStage::Gate,
        class: Class::Land,
        ..options(false)
    };
    let suite = |package: &str, count: usize| {
        let cases = (0..count)
            .map(|i| {
                (
                    format!("t{i}"),
                    serde_json::json!({"ignored": false, "filter-match":{"status":"matches"}}),
                )
            })
            .collect::<serde_json::Map<_, _>>();
        serde_json::json!({"binary-id":package, "binary-name":package, "package-name":package, "testcases": cases})
    };
    let list = |others| {
        *w.launcher.listing.lock().unwrap() = serde_json::json!({
            "rust-suites": {"core": suite("core", 422), "other": suite("other", others)}
        })
        .to_string();
    };
    let event = |pkg: &str, i: usize, result: &str| {
        format!(r#"{{"type":"test","event":"{result}","name":"{pkg}::{pkg}$t{i}"}}"#) + "\n"
    };
    list(1);
    let mut partial = event("other", 0, "ok");
    for i in 0..277 {
        partial += &event("core", i, if i < 271 { "ok" } else { "failed" });
    }
    partial += &event("core", 277, "started");
    w.launcher
        .nextest_failures
        .lock()
        .unwrap()
        .push_back(partial);
    fs::write(w.dir.join("ended"), "").unwrap();
    let result = crate::supervise::ResultFile {
        exit: Some(101),
        output: w.dir.join("output.log"),
        usage: Usage::default(),
        hung: false,
    };
    fs::write(
        w.dir.join("result.json"),
        serde_json::to_vec(&result).unwrap(),
    )
    .unwrap();
    let first = w.checks.gate(&w.ctx, &tree, &landing);
    assert!(!first.run.passed());
    assert!(!first.finished.contains("rs"));
    assert_eq!(first.run.skipped, 423);
    assert_eq!(w.hub.stored_results().len(), 272);
    fs::remove_file(w.dir.join("ended")).unwrap();

    // One pass depended on a changed file. Five tests are new in that package.
    w.git.set_tree_id(&w.dir, "revised");
    w.git
        .set_object("data/core.json", Oid::new("d".repeat(40)).unwrap());
    list(6);
    let mut retry = String::new();
    for i in 271..422 {
        retry += &event("core", i, if i == 271 { "failed" } else { "ok" });
    }
    for i in 0..6 {
        retry += &event("other", i, "ok");
    }
    w.launcher
        .nextest_failures
        .lock()
        .unwrap()
        .extend([retry, event("core", 271, "failed")]);
    let second = w.checks.gate(&w.ctx, &tree, &landing);
    assert!(!second.run.passed());
    assert_eq!(second.run.from_cache, 271);
    assert_eq!(second.run.outcomes.len(), 428);
    assert_eq!(second.run.count(Outcome::Pass), 427);
    assert_eq!(outcome(&second.run, "rs:core::t271"), Outcome::Fail);
    let runs: Vec<_> = w
        .launcher
        .commands("cargo")
        .into_iter()
        .filter(|args| args[2] == "run")
        .map(|args| args.join(" ").matches("binary_id(").count())
        .collect();
    assert_eq!(runs, [423, 157, 1], "only the failure needs confirmation");
}

/// A train lists two families in parallel. The listing fails only once
/// nextest has started, and nextest stays open until the worker sees why.
struct ListingPanic {
    script: Arc<ScriptLauncher>,
    started: Gate,
    release: Gate,
}

impl Launcher for ListingPanic {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.script.run(spec)
    }

    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        let mut result = self.script.run(spec);
        if spec.args[0] == "lister" {
            self.started.pass();
            fs::write(&result.output, "listing panicked at src/list.rs:17").unwrap();
            result.exit = Some(1);
        } else if spec.args[0] == "cargo" && spec.args[2] == "run" {
            self.started.open();
            self.release.pass();
            assert!(cancelled(), "the gate left the peer running");
            let ended = crate::supervise::ResultFile {
                exit: None,
                output: result.output.clone(),
                usage: Usage::default(),
                hung: false,
            };
            fs::write(
                self.script.dir.join("result.json"),
                serde_json::to_vec(&ended).unwrap(),
            )
            .unwrap();
            result.exit = None;
        }
        result
    }
}

fn train_world(failed: Vec<CheckName>, conflicts: Vec<String>) -> (World, RunOptions) {
    let manifest = MANIFEST.replacen("needs = [\"deps\"]", "needs = []", 1);
    let mut w = world(&manifest, &["src/a.py"], FakeHistory::default());
    w.ctx.config.candidate.enabled = true;
    w.ctx.config.train.enabled = true;
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.config.gate.stream_fail_fast = true;
    w.git.set_tree_id(&w.dir, "original");
    let ticket = "tk.7".parse::<ignite_core::ids::TicketId>().unwrap();
    w.hub.set_train_gate(
        ticket.clone(),
        ignite_core::protocol::hub::TrainGate {
            failed,
            witnesses: Vec::new(),
            conflicts,
        },
    );
    let landing = RunOptions {
        verb: "land".into(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some(ticket),
        ..options(false)
    };
    (w, landing)
}

#[test]
fn a_train_listing_reports_its_panic_before_nextest_ends_and_retries_only_unproved_checks() {
    use crate::steps::{Kind, Work};
    let (mut w, landing) = train_world(
        vec![name("unit:a"), name("rs:core::a"), name("rs:core::b")],
        vec!["src/a.py".into()],
    );
    let mut list: serde_json::Value = serde_json::from_str(NEXTEST_LISTING).unwrap();
    let cases = &mut list["rust-suites"]["core"]["testcases"];
    cases["b"] = cases["a"].clone();
    *w.launcher.listing.lock().unwrap() = list.to_string();
    let tree = TreeId::new("tree-01").unwrap();
    *w.launcher.nextest_run.lock().unwrap() = r#"{"type":"test","event":"ok","name":"core::core$a"}
{"type":"test","event":"failed","name":"core::core$b"}"#
        .into();
    let peer = Arc::new(ListingPanic {
        script: w.launcher.clone(),
        started: Gate::default(),
        release: Gate::default(),
    });
    w.ctx.launcher = peer.clone();
    let activity = crate::steps::global().begin(Kind::Verb("land".into()), Work::default());
    let heard = activity.subscribe();
    let first = std::thread::scope(|scope| {
        let runner = scope.spawn(|| {
            let _entered = activity.enter();
            w.checks.gate(&w.ctx, &tree, &landing)
        });
        let detail = loop {
            let Ok(line) = heard.recv_timeout(std::time::Duration::from_secs(120)) else {
                peer.started.open();
                peer.release.open();
                panic!("missing listing failure");
            };
            if line.starts_with("First confirmed failure · ") {
                break line;
            }
        };
        let pending = !runner.is_finished();
        let failed = activity.view().failed;
        peer.release.open();
        assert!(pending);
        assert_eq!(failed, ["unit:*"]);
        assert!(
            detail.contains("listing panicked at src/list.rs:17"),
            "{detail}"
        );
        runner.join().unwrap()
    });
    assert!(!first.run.passed());
    assert_eq!(first.run.incomplete_families[0].0, "unit");
    let saved = w.hub.stored_results();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].key.check, name("rs:core::a"));
    assert_eq!(saved[0].outcome, Outcome::Pass);

    w.ctx.launcher = w.launcher.clone();
    fs::remove_file(w.dir.join("result.json")).unwrap();
    // The fake lister and nextest share one listing file. The Rust
    // listing is already kept under its original inputs.
    *w.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.into();
    *w.launcher.nextest_run.lock().unwrap() =
        r#"{"type":"test","event":"ok","name":"core::core$b"}"#.into();
    let retry = w.checks.gate(&w.ctx, &tree, &landing);
    assert!(retry.run.passed(), "{retry:?}");
    assert_eq!(retry.run.from_cache, 1);
    assert_eq!(retry.run.count(Outcome::Pass), 3);
}

#[test]
fn a_train_confirms_a_nextest_failure_before_starting_another_batch() {
    use crate::steps::{Kind, Work};
    let batch = crate::checks::split::NATIVE_BATCH;
    let names = (0..=batch)
        .map(|i| name(&format!("rs:core::t{i:04}")))
        .collect();
    let (w, landing) = train_world(names, Vec::new());
    let mut list: serde_json::Value = serde_json::from_str(NEXTEST_LISTING).unwrap();
    let cases = &mut list["rust-suites"]["core"]["testcases"];
    let case = cases.as_object_mut().unwrap().remove("a").unwrap();
    let failure = r#"{"type":"test","event":"failed","name":"core::core$t0000","stdout":"panicked at src/check.rs:42:1:\nwrong value"}"#;
    let mut output = format!("{failure}\n");
    for i in 0..=batch {
        cases[format!("t{i:04}")] = case.clone();
        if i > 0 && i < batch {
            let _ = writeln!(
                output,
                r#"{{"type":"test","event":"ok","name":"core::core$t{i:04}"}}"#
            );
        }
    }
    *w.launcher.listing.lock().unwrap() = list.to_string();
    w.launcher
        .nextest_failures
        .lock()
        .unwrap()
        .extend([output, failure.into()]);
    let activity = crate::steps::global().begin(Kind::Verb("land".into()), Work::default());
    let _entered = activity.enter();
    let gated = w
        .checks
        .gate(&w.ctx, &TreeId::new("tree-01").unwrap(), &landing);
    assert!(!gated.run.passed());
    assert_eq!(activity.view().failed, ["rs:core::t0000"]);
    assert_eq!(outcome(&gated.run, "rs:core::t0000"), Outcome::Fail);
    assert_eq!(gated.run.skipped, 1);
    let runs: Vec<_> = w
        .launcher
        .commands("cargo")
        .into_iter()
        .filter(|args| args[2] == "run")
        .map(|args| args.join(" ").matches("binary_id(").count())
        .collect();
    assert_eq!(runs, [batch, 1]);

    // A forced retry must still run the whole set, including the test
    // the failed gate never started.
    let mut passes = String::new();
    for i in 0..=batch {
        let _ = writeln!(
            passes,
            r#"{{"type":"test","event":"ok","name":"core::core$t{i:04}"}}"#
        );
    }
    *w.launcher.nextest_run.lock().unwrap() = passes;
    let rerun = RunOptions {
        rerun: true,
        ..landing
    };
    let retry = w
        .checks
        .gate(&w.ctx, &TreeId::new("tree-01").unwrap(), &rerun);
    assert!(retry.run.passed(), "{retry:?}");
    assert_eq!(retry.run.from_cache, 0);
    assert_eq!(retry.run.count(Outcome::Pass), batch + 1);
}
