use super::*;

#[test]
fn a_listing_with_many_refused_names_quotes_only_the_first_few() {
    let refused: Vec<String> = (0..74).map(|n| format!("\"bad {n}\" (spaces)")).collect();
    let message = refused_message("pytest", &refused);
    assert!(message.contains("named 74 check(s)"), "{message}");
    assert!(message.contains("\"bad 2\""), "{message}");
    assert!(!message.contains("\"bad 3\""), "{message}");
    assert!(message.ends_with("and 71 more"), "{message}");
    let few = refused_message("pytest", &refused[..2]);
    assert!(few.ends_with("\"bad 1\" (spaces)"), "{few}");
}

/// A `jsonl` family that needs a product built per package failed every check with
/// "crate-closure: the check belongs to no package", because a listing line could not name
/// its package. It now can.
#[test]
fn a_jsonl_listing_line_names_its_package() {
    let listed = jsonl_list(
        "{\"check\": \"alloc:core\", \"package\": \"core\"}\n",
        "alloc",
    );
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].package.as_deref(), Some("core"));
}

#[test]
fn jsonl_listing_and_results() {
    let listing = "building...\n\
        {\"check\": \"py:t/test_a.py::one\", \"inputs\": [\"t/a.py\"]}\n\
        {\"check\": \"other:x\"}\n\
        {\"check\": \"py:t/test_a.py::two\", \"digest\": \"d1\"}\n";
    let listed = jsonl_list(listing, "py");
    assert_eq!(listed.len(), 2);
    assert_eq!(listed[0].package, None);
    assert_eq!(*listed[0].inputs, ["t/a.py"]);
    assert_eq!(listed[0].digest, None);
    assert_eq!(listed[1].digest.as_deref(), Some("d1"));
    let results = "{\"check\": \"py:a\", \"outcome\": \"incomplete\"}\n\
        {\"check\": \"py:a\", \"outcome\": \"fail\", \"at\": \"a.py:3\", \"message\": \"no\"}\n\
        {\"check\": \"py:b\", \"outcome\": \"incomplete\", \"reason\": \"cannot-run\"}\n";
    let reported = jsonl_results(results);
    assert_eq!(reported.len(), 2);
    assert_eq!(reported[0].outcome, Outcome::Fail);
    assert_eq!(reported[0].at.as_deref(), Some("a.py:3"));
    assert_eq!(reported[0].reason, None);
    assert_eq!(reported[1].reason, Some(IncompleteReason::CannotRun));
}

#[test]
fn a_refused_check_name_makes_the_listing_incomplete() {
    let listing = "{\"check\": \"ui:a land is played\"}\n\
        {\"check\": \"ui:fine\"}\n\
        {\"check\": \"other:a b\"}\n\
        {\"progress\": 3}\n";
    let listed = jsonl_list(listing, "ui");
    let names: Vec<&str> = listed.iter().map(|l| l.check.as_str()).collect();
    assert_eq!(names, ["ui:fine", "ui:listing"]);
    assert_eq!(listed[0].refused, None);
    let why = listed[1].refused.as_deref().unwrap();
    assert!(why.contains("\"ui:a land is played\""), "{why}");
    assert!(!why.contains("other:"), "{why}");
}

#[test]
fn a_later_pass_does_not_hide_a_failure_of_the_same_check() {
    let results = "{\"check\": \"py:a\", \"outcome\": \"fail\", \"at\": \"a.py:3\"}\n\
        {\"check\": \"py:a\", \"outcome\": \"pass\"}\n\
        {\"check\": \"py:b\", \"outcome\": \"incomplete\"}\n\
        {\"check\": \"py:b\", \"outcome\": \"pass\"}\n";
    let reported = jsonl_results(results);
    let outcome = |check: &str| reported.iter().find(|r| r.check.as_str() == check).unwrap();
    assert_eq!(outcome("py:a").outcome, Outcome::Fail);
    assert_eq!(outcome("py:a").at.as_deref(), Some("a.py:3"));
    assert_eq!(outcome("py:b").outcome, Outcome::Pass);
}

#[test]
fn a_partial_pass_is_no_verdict_until_the_last_step_reports() {
    // `py:a` passed its first step and the command ended; `py:b` finished both steps;
    // `py:c` failed a partial step, which stands.
    let results = "{\"check\": \"py:a\", \"outcome\": \"pass\", \"partial\": true}\n\
        {\"check\": \"py:b\", \"outcome\": \"pass\", \"partial\": true}\n\
        {\"check\": \"py:c\", \"outcome\": \"fail\", \"partial\": true}\n\
        {\"check\": \"py:b\", \"outcome\": \"pass\"}\n";
    for reported in [jsonl_results(results), jsonl_results_cut_short(results)] {
        let outcome = |c: &str| reported.iter().find(|r| r.check.as_str() == c).unwrap();
        assert_eq!(outcome("py:a").outcome, Outcome::Incomplete);
        assert_eq!(outcome("py:a").reason, None);
        assert_eq!(outcome("py:c").outcome, Outcome::Fail);
    }
    let whole = jsonl_results(results);
    let b = whole.iter().find(|r| r.check.as_str() == "py:b").unwrap();
    assert_eq!(b.outcome, Outcome::Pass);
}

#[test]
fn a_check_is_unkeyed_if_any_of_its_lines_is() {
    let results = "{\"check\": \"py:a\", \"outcome\": \"pass\", \"partial\": true, \"unkeyed\": true}\n\
        {\"check\": \"py:a\", \"outcome\": \"pass\"}\n\
        {\"check\": \"py:b\", \"outcome\": \"fail\"}\n\
        {\"check\": \"py:b\", \"outcome\": \"pass\", \"unkeyed\": true}\n\
        {\"check\": \"py:c\", \"outcome\": \"pass\"}\n";
    let reported: Vec<_> = jsonl_results(results)
        .into_iter()
        .map(|r| (r.check.as_str().to_owned(), r.outcome, r.unkeyed))
        .collect();
    assert_eq!(
        reported,
        [
            ("py:a".to_owned(), Outcome::Pass, true),
            ("py:b".to_owned(), Outcome::Fail, true),
            ("py:c".to_owned(), Outcome::Pass, false),
        ]
    );
}

#[test]
fn jsonl_run_puts_each_name_in_its_own_argument() {
    let a = CheckName::new("py:t/a.py::x").unwrap();
    let b = CheckName::new("py:t/b.py::y").unwrap();
    assert_eq!(
        jsonl_run("tool run py {checks} --fast", &[&a, &b]),
        [
            "tool",
            "run",
            "py",
            "py:t/a.py::x",
            "py:t/b.py::y",
            "--fast"
        ]
    );
    assert_eq!(jsonl_run("tool", &[&a]), ["tool", "py:t/a.py::x"]);
}

const LISTING: &str = r#"{"rust-build-meta": {}, "test-count": 3, "rust-suites": {
    "core": {"binary-id": "core", "binary-name": "core", "package-name": "core",
      "testcases": {
        "ids::tests::a": {"ignored": false, "filter-match": {"status": "matches"}},
        "ids::tests::slow": {"ignored": true, "filter-match": {"status": "matches"}}}},
    "cli::cli": {"binary-id": "cli::cli", "binary-name": "cli", "package-name": "cli",
      "testcases": {
        "runs": {"ignored": false, "filter-match": {"status": "matches"}}}}}}"#;

fn listing() -> Vec<Listed> {
    nextest_list(&LISTING.replace('\n', " "), "rust").unwrap()
}

#[test]
fn nextest_listing_names_checks_by_binary_and_test() {
    let names: Vec<String> = listing().iter().map(|l| l.check.to_string()).collect();
    assert_eq!(names, ["rust:cli::cli::runs", "rust:core::ids::tests::a"]);
    assert_eq!(listing()[0].package.as_deref(), Some("cli"));
}

#[test]
fn nextest_distinguishes_an_empty_listing_from_missing_or_malformed_output() {
    assert!(
        nextest_list(r#"{"rust-suites": {}}"#, "rust")
            .unwrap()
            .is_empty()
    );
    for output in [
        "Finished",
        r#"{"rust-suites": null}"#,
        r#"{"rust-suites": {"core": {}}}"#,
    ] {
        assert!(nextest_list(output, "rust").is_none(), "{output}");
    }
}

#[test]
fn nextest_results_match_libtest_names_and_find_the_panic() {
    let output = r#"{"type":"suite","event":"started","test_count":2}
{"type":"test","event":"started","name":"core::core$ids::tests::a"}
{"type":"test","event":"failed","name":"core::core$ids::tests::a","stdout":"thread 'a' panicked at src/ids.rs:88:5:\nleft: 14\nright: 12\n"}
{"type":"test","event":"started","name":"cli::cli$runs"}
"#;
    let reported = nextest_results(output, &listing());
    assert_eq!(reported.len(), 1, "the unfinished test is not reported");
    assert_eq!(reported[0].check.as_str(), "rust:core::ids::tests::a");
    assert_eq!(reported[0].at.as_deref(), Some("src/ids.rs:88"));
    assert_eq!(reported[0].message.as_deref(), Some("left: 14  right: 12"));
}

/// A run cancelled by SIGTERM reports the test it killed as failed in its JSON; only the
/// status line says a signal ended it. A test that failed on its own in the same run is not
/// marked.
#[test]
fn nextest_marks_a_test_a_signal_killed_as_interrupted() {
    let output = r#"{"type":"test","event":"failed","name":"core::core$ids::tests::a","stdout":"test a ... \n"}
{"type":"test","event":"failed","name":"cli::cli$runs","stdout":"thread 'runs' panicked at src/cli.rs:9:5:\nno\n"}
  Cancelling due to signal: 1 test still running
 SIGTERM [   0.036s] ( 890/1376) core ids::tests::a
    FAIL [   0.033s] ( 154/1376) cli::cli runs
warning: 486/1376 tests were not run due to signal
"#;
    let reported = nextest_results(output, &listing());
    let interrupted: Vec<(&str, bool)> = reported
        .iter()
        .map(|r| (r.check.as_str(), r.interrupted))
        .collect();
    assert_eq!(
        interrupted,
        [
            ("rust:core::ids::tests::a", true),
            ("rust:cli::cli::runs", false)
        ]
    );
}

#[test]
fn nextest_run_selects_each_test_exactly() {
    let listed = listing();
    let targets: Vec<&Target> = listed.iter().filter_map(|l| l.target.as_ref()).collect();
    let args = nextest_run_command(None, &[], &[], &targets);
    assert_eq!(
        args.last().unwrap(),
        "(binary_id(=cli::cli) & test(=runs)) | (binary_id(=core) & test(=ids::tests::a))"
    );
}

#[test]
fn nextest_commands_select_the_packages_named_or_the_whole_workspace() {
    let exclude = ["slow".to_owned()];
    let list = "cargo nextest list {packages} --message-format json";
    assert_eq!(
        nextest_list_command(Some(list), &[], &exclude).join(" "),
        "cargo nextest list --workspace --exclude slow --message-format json"
    );
    let packages = ["cli".to_owned(), "core".to_owned()];
    let run = "cargo nextest run {packages} --message-format libtest-json-plus";
    let args = nextest_run_command(Some(run), &packages, &exclude, &[]);
    assert_eq!(
        args[..8].join(" "),
        "cargo nextest run -p cli -p core --message-format"
    );
}
