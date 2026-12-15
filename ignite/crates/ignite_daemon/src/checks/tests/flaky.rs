//! What a flaky report keeps from the command in which its check failed.

use super::*;
use ignite_core::protocol::hub::OUTPUT_TAIL_LINES;

/// A cargo-nextest run that a SIGTERM cancelled: nextest reports the test it killed as failed
/// in its JSON, and only its status line names the signal.
const CANCELLED: &str = "\
{\"type\":\"test\",\"event\":\"failed\",\"name\":\"core::core$a\",\"stdout\":\"test a ... \\n\"}
  Cancelling due to signal: 1 test still running
     SIGTERM [   0.036s] (   1/1) core a
warning: 0/1 tests were not run due to signal
";

fn nextest_flake(listing: &str, failed: String, passed: &str) -> World {
    let world = world(MANIFEST, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = listing.to_owned();
    *world.launcher.nextest_run.lock().unwrap() = passed.to_owned();
    world
        .launcher
        .nextest_failures
        .lock()
        .unwrap()
        .push_back(failed);
    world
}

const PASS_A: &str = r#"{"type":"test","event":"ok","name":"core::core$a"}"#;
const PASS_B: &str = r#"{"type":"test","event":"ok","name":"core::core$b"}"#;

#[test]
fn a_test_a_signal_killed_and_that_then_passed_is_reported_interrupted() {
    let world = nextest_flake(NEXTEST_LISTING, CANCELLED.to_owned(), PASS_A);
    let run = run(&world, &["rs:core::a"]);
    assert_eq!(outcome(&run, "rs:core::a"), Outcome::Flaky);
    let flaky = world.hub.flaky_reports();
    assert_eq!(flaky.len(), 1);
    assert!(flaky[0].interrupted, "{:?}", flaky[0]);
    assert_eq!(flaky[0].failed_in_command, 1);
}

#[test]
fn each_flaky_nextest_report_keeps_its_own_assertion_from_the_failed_command() {
    let listing = NEXTEST_LISTING.replace(
        r#""testcases": {"#,
        r#""testcases": {"b": {"ignored": false, "filter-match": {"status": "matches"}}, "#,
    );
    let a = serde_json::json!({
        "type": "test", "event": "failed", "name": "core::core$a",
        "stdout": format!(
            "{}thread 'a' panicked at src/a.rs:10:5:\nassertion `left == right` failed\n  left: 14\n right: 12\n",
            "setup log\n".repeat(60)
        )
    });
    let b = serde_json::json!({
        "type": "test", "event": "failed", "name": "core::core$b",
        "stdout": "thread 'b' panicked at src/b.rs:20:5:\nmissing the expected record\n"
    });
    let noise = format!("{PASS_A}\n").replace("core$a", "core$unrelated");
    let failed = format!("{a}\n{b}\n{}Summary: 2 failed\n", noise.repeat(60));
    let world = nextest_flake(&listing, failed, &format!("{PASS_A}\n{PASS_B}"));
    let run = run(&world, &["rs:core::a", "rs:core::b"]);
    assert_eq!(outcome(&run, "rs:core::a"), Outcome::Flaky);
    assert_eq!(outcome(&run, "rs:core::b"), Outcome::Flaky);

    let reports = world.hub.flaky_reports();
    assert_eq!(reports.len(), 2);
    let a = reports
        .iter()
        .find(|r| r.check.as_str() == "rs:core::a")
        .unwrap();
    let b = reports
        .iter()
        .find(|r| r.check.as_str() == "rs:core::b")
        .unwrap();
    assert!(!a.command.is_empty());
    assert_eq!(a.command, b.command);
    for report in &reports {
        assert_eq!(report.failed_in_command, 2);
        assert!(report.output.lines().count() <= OUTPUT_TAIL_LINES);
        assert!(report.output.contains("Summary: 2 failed"));
        assert!(
            report
                .output
                .contains(&format!("Captured output from {}", report.check))
        );
    }
    assert!(a.output.contains("src/a.rs:10:5"));
    assert!(a.output.contains("left: 14\n right: 12"));
    assert!(!a.output.contains("src/b.rs"));
    assert!(b.output.contains("src/b.rs:20:5"));
    assert!(b.output.contains("missing the expected record"));
    assert!(!b.output.contains("src/a.rs"));
}

#[test]
fn a_flaky_nextest_report_without_captured_output_keeps_the_command_tail() {
    let event = r#"{"type":"test","event":"failed","name":"core::core$a"}"#;
    let lines: Vec<_> = (0..60).map(|n| format!("command output {n}")).collect();
    let world = nextest_flake(
        NEXTEST_LISTING,
        format!("{event}\n{}", lines.join("\n")),
        PASS_A,
    );
    let run = run(&world, &["rs:core::a"]);
    assert_eq!(outcome(&run, "rs:core::a"), Outcome::Flaky);
    let reports = world.hub.flaky_reports();
    assert_eq!(reports.len(), 1);
    assert_eq!(
        reports[0].output,
        lines[lines.len() - OUTPUT_TAIL_LINES..].join("\n")
    );
}

#[test]
fn a_flaky_report_counts_every_check_that_failed_in_its_command() {
    let world = jsonl_world();
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("pass")]);
    world
        .launcher
        .script("unit:b", &[Some("fail"), Some("fail")]);
    run(&world, &["unit:a", "unit:b"]);
    let flaky = world.hub.flaky_reports();
    assert_eq!(flaky.len(), 1);
    assert_eq!(flaky[0].check.as_str(), "unit:a");
    assert_eq!(flaky[0].failed_in_command, 2);
    assert!(
        !flaky[0].interrupted,
        "a reported failure is the check's own"
    );
}
