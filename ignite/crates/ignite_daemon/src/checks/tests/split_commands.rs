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
