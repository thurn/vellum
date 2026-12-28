//! Builds that fail inside a check command.

use super::*;
use crate::build::repair::SUSPECT_FILE;

#[test]
fn a_jsonl_build_failure_stops_after_one_attempt_without_blaming_the_prerequisite() {
    let world = jsonl_world();
    world.launcher.script("unit:a", &[Some("build-failed")]);
    let run = run(&world, &["unit:a", "unit:b"]);
    assert_eq!(world.launcher.commands("runner").len(), 1);
    assert_eq!(outcome(&run, "unit:a"), Outcome::Incomplete);
    assert_eq!(outcome(&run, "unit:b"), Outcome::Pass);
    assert!(
        run.build_failures.is_empty(),
        "the shared deps build succeeded"
    );
    let failure = &run.failures[0];
    assert_eq!(failure.reason, Some(IncompleteReason::BuildFailed));
    assert!(
        failure
            .message
            .as_deref()
            .unwrap()
            .contains("no space left")
    );
    let output = fs::read_to_string(failure.output.as_ref().unwrap()).unwrap();
    assert!(output.contains("no space left"), "{output}");
}

#[test]
fn a_nonzero_exit_explained_by_a_build_failure_keeps_the_last_pass() {
    let world = jsonl_world();
    let result = RunResult {
        exit: Some(1),
        output: world.dir.join("adapter.log"),
        usage: Usage::default(),
        hung: false,
    };
    let lines = r#"{"check":"unit:a","outcome":"incomplete","reason":"build-failed"}
{"check":"unit:b","outcome":"pass"}"#;
    let reports = adapters::jsonl_command_results(lines, &result);
    assert_eq!(reports[0].reason, Some(IncompleteReason::BuildFailed));
    assert_eq!(reports[1].outcome, Outcome::Pass);
}

/// Cargo's lines when a test target failed to link in a tree whose incremental build was
/// damaged, shortened.
const LINK_FAILURE: &str = "\
error: linking with `cc` failed: exit status: 1
  = note: Undefined symbols for architecture arm64:
          ld: symbol(s) not found for architecture arm64
error: could not compile `core` (test \"core\") due to 1 previous error
";

const PASSED: &str = "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"core::core$a\"}\n";

fn nextest_world() -> World {
    let world = world(MANIFEST, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = NEXTEST_LISTING.to_owned();
    *world.launcher.nextest_run.lock().unwrap() = PASSED.to_owned();
    world
}

fn nextest_runs(world: &World) -> usize {
    world
        .launcher
        .commands("cargo")
        .iter()
        .filter(|args| args.iter().any(|a| a == "run"))
        .count()
}

#[test]
fn a_stopped_nextest_run_neither_retries_nor_caches_a_failure() {
    let world = nextest_world();
    let target = world.dir.join("out");
    fs::create_dir_all(&target).unwrap();
    // The supervisor has ended the command. The verb has yet to see the stop request.
    fs::write(world.dir.join("ended"), "").unwrap();
    fs::write(
        world.dir.join("result.json"),
        serde_json::to_vec(&crate::supervise::ResultFile {
            exit: Some(101),
            output: world.dir.join("output.log"),
            usage: Usage::default(),
            hung: false,
        })
        .unwrap(),
    )
    .unwrap();
    // Nextest reports a failed test for the process it cancelled with SIGTERM.
    world.launcher.nextest_run.lock().unwrap().clear();
    let cancelled = concat!(
        "  Cancelling due to signal: 1 test still running\n",
        r#"{"type":"test","event":"failed","name":"core::core$a","stdout":""}"#,
        "\n",
    );
    world
        .launcher
        .nextest_failures
        .lock()
        .unwrap()
        .push_back(cancelled.to_owned());

    let run = run(&world, &["rs:core::a"]);

    assert!(!run.passed());
    assert_eq!(run.skipped, 1);
    assert!(run.outcomes.is_empty());
    assert_eq!(nextest_runs(&world), 1);
    assert_eq!(cached(&world, "rs:core::a"), None);
    assert!(target.join(SUSPECT_FILE).is_file());
}

/// The family `rs` needs the product `deps`, whose target directory is `out`.
fn incremental(world: &World) -> PathBuf {
    let incremental = world.dir.join("out").join("debug").join("incremental");
    fs::create_dir_all(
        incremental
            .join("core-1imqhd34qdwcf")
            .join("s-hoa6uqen2b-0h7-abc"),
    )
    .unwrap();
    fs::create_dir_all(incremental.join("other-3nuzzneutc6f3")).unwrap();
    incremental
}

/// In one landing tree, every run of the Rust checks failed to link a test target in a few
/// seconds; the checks were counted as unreported, held off for an hour, and `master` waited.
/// The crate's incremental work is now cleared and the run made once more, which passes.
#[test]
fn a_run_whose_build_fails_to_link_is_cleared_and_run_once_more() {
    let world = nextest_world();
    let incremental = incremental(&world);
    world
        .launcher
        .nextest_failures
        .lock()
        .unwrap()
        .push_back(LINK_FAILURE.to_owned());

    let run = run(&world, &["rs:core::a"]);
    assert!(run.passed(), "{run:?}");
    assert_eq!(outcome(&run, "rs:core::a"), Outcome::Pass);
    assert_eq!(nextest_runs(&world), 2);
    assert!(!incremental.join("core-1imqhd34qdwcf").exists());
    assert!(incremental.join("other-3nuzzneutc6f3").exists());
}

/// A build that still fails is a failed build: its checks wait on it, are not run twice more
/// as unreported checks would be, and say so with the reason tip verification never holds off.
#[test]
fn a_run_whose_build_keeps_failing_leaves_its_checks_waiting_on_the_build() {
    let world = nextest_world();
    incremental(&world);
    for _ in 0..4 {
        world
            .launcher
            .nextest_failures
            .lock()
            .unwrap()
            .push_back(LINK_FAILURE.to_owned());
    }
    let run = run(&world, &["rs:core::a"]);
    assert_eq!(outcome(&run, "rs:core::a"), Outcome::Incomplete);
    assert_eq!(nextest_runs(&world), 2, "one repair, then no retries");
    assert_eq!(run.build_failures.len(), 1, "{:?}", run.build_failures);
    assert_eq!(run.build_failures[0].0, "deps");
    let failure = run.failures.iter().find(|f| f.check == name("rs:core::a"));
    let failure = failure.expect("the check's failure");
    assert_eq!(failure.reason, Some(IncompleteReason::BuildFailed));
    assert_eq!(failure.message.as_deref(), Some(BUILD_FAILED));
}

/// A source error is not repaired: it fails the same way after a clean build.
#[test]
fn a_run_whose_build_has_a_source_error_is_not_run_again() {
    let world = nextest_world();
    let incremental = incremental(&world);
    world.launcher.nextest_failures.lock().unwrap().push_back(
        "error[E0308]: mismatched types\n\
         error: could not compile `core` (lib) due to 1 previous error\n"
            .to_owned(),
    );
    let run = run(&world, &["rs:core::a"]);
    assert_eq!(outcome(&run, "rs:core::a"), Outcome::Incomplete);
    assert_eq!(nextest_runs(&world), 1);
    assert!(incremental.join("core-1imqhd34qdwcf").exists());
}

/// A run ended partway marks its target directory, and the next run clears the crates whose
/// compile it left unfinished before it starts.
#[test]
fn a_run_after_one_ended_partway_clears_its_unfinished_compiles() {
    let world = nextest_world();
    let incremental = incremental(&world);
    let target = world.dir.join("out");
    fs::write(target.join(SUSPECT_FILE), "").unwrap();
    fs::create_dir_all(
        incremental
            .join("other-3nuzzneutc6f3")
            .join("s-1-2-working"),
    )
    .unwrap();

    let run = run(&world, &["rs:core::a"]);
    assert!(run.passed(), "{run:?}");
    assert!(!incremental.join("other-3nuzzneutc6f3").exists());
    assert!(incremental.join("core-1imqhd34qdwcf").exists());
    assert!(!target.join(SUSPECT_FILE).exists());
}

/// A listing whose build the machine never started says so in words that tip verification does
/// not report as a failing build.
#[test]
fn a_listing_whose_build_never_started_does_not_say_the_build_failed() {
    let manifest = r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
inputs = ["src"]
list = "lister"
run = "runner {checks}"
platforms = "any"
needs = ["unit-build"]

[product.unit-build]
build = "builder"
inputs = ["src"]
outputs = ["unit-out"]
"#;
    let world = world(manifest, &[], FakeHistory::default());
    let tree = TreeId::new("t-1").unwrap();
    let output = world.dir.join("unit-build.log");
    let stopped = format!("{}stopped waiting", crate::build::NOT_STARTED);
    std::fs::write(&output, stopped).unwrap();
    // A tip round asks once more for a build that never started.
    for _ in 0..2 {
        let result = ignite_core::traits::BuildResult::Failed {
            output: output.clone(),
            usage: Usage::default(),
        };
        world.builds.script(&tree, "unit-build", result);
    }

    let set = world.checks.regression_checks(&world.ctx, &tree).unwrap();

    assert_eq!(set.unlisted.len(), 1);
    let message = &set.unlisted[0].message;
    assert!(
        message.ends_with(&format!("{LISTING_BUILD_NOT_RUN}unit-build")),
        "{message}"
    );
}

/// A family like one that checks each card with a program that holds every card: the program
/// lists the checks, and a digest says what a check reads of the other cards.
const CARDS: &str = r#"
[product.player]
build = "build-player"
inputs = ["engine/lib.rs", "cards/*.rs"]
outputs = ["out"]

[family.card]
stage = "gate"
cpu_minutes = 1.0
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["player"]
list = "lister"
run = "runner {checks}"
inputs = ["lock"]
digest_inputs = ["cards/*.rs"]
gate_inputs = { "card:a" = ["cards/a.rs"] }
gate_inputs_run_on_replay = true
"#;

/// What a replay of an edit of `cards/a.rs` did after its gate passed.
struct Replayed {
    ran: Vec<String>,
    built: usize,
    /// The reasons of the builds it left out.
    skipped: Vec<Option<String>>,
}

/// Replays the edit of `cards/a.rs` over commits that edited `landed`. `seen` says whether the
/// family's newest listing was made from the files the gate judged.
fn replay_card(landed: &str, seen: bool) -> Replayed {
    use crate::land::both_sides::Sides;
    use crate::land::env::{ChecksGate, GateTree, LandGate};
    let mut world = world(CARDS, &["cards/a.rs"], FakeHistory::default());
    let files = [
        "lock",
        "engine/lib.rs",
        "cards/a.rs",
        "cards/b.rs",
        "cards/new.rs",
    ];
    let old = Oid::new("a".repeat(40)).unwrap();
    for path in files.into_iter().chain(["cards", "engine"]) {
        world.git.set_object(path, old.clone());
    }
    let mut trees = FakeTrees::new(&world.dir, &["cards/a.rs"]);
    trees.tracked = files.map(str::to_owned).to_vec();
    let local = ignite_store::local::open_in_memory().unwrap();
    world.checks = daemon(&world, local, trees);
    *world.launcher.listing.lock().unwrap() =
        r#"{"check": "card:a", "inputs": ["cards/a.rs"], "digest": "1"}
{"check": "card:b", "inputs": ["cards/b.rs"], "digest": "2"}"#
            .to_owned();
    let tree = TreeId::new("tree-01").unwrap();
    let gate = world.checks.gate(&world.ctx, &tree, &options(false));
    assert!(gate.run.passed(), "{gate:?}");

    let gated = Commit::new("9a7ed00").unwrap();
    let judged = if seen { "a" } else { "d" };
    let judged = Oid::new(judged.repeat(40)).unwrap();
    world.git.set_object_at(&gated, "cards", old.clone());
    world.git.set_object_at(&gated, "cards/b.rs", old);
    world.git.set_object_at(&gated, "cards/a.rs", judged);
    for path in [landed, landed.split_once('/').unwrap().0] {
        let new = Oid::new("b".repeat(40)).unwrap();
        world.git.set_object(path, new);
    }
    let built = ignite_core::traits::BuildResult::Built {
        usage: Usage::default(),
        units: vec![],
    };
    world.builds.script(&tree, "player", built);
    let requested = world.builds.requests().len();
    let sides = Sides {
        change: vec!["cards/a.rs".to_owned()],
        landed: vec![landed.to_owned()],
        gated: Some(gated),
        ..Sides::default()
    };
    let mut replay = options(false);
    replay.verb = "replay".to_owned();
    let at = GateTree {
        tree,
        path: world.dir.clone(),
    };
    let ran = ChecksGate {
        checks: world.checks.clone(),
    }
    .run_checks_and_families(
        &world.ctx,
        &at,
        &[],
        &["card".to_owned()],
        Some(&sides),
        &replay,
    );
    let records = world.hub.stored_records();
    let skipped = records.iter().filter(|r| r.verb == "build-skipped");
    Replayed {
        ran: ran.iter().map(|v| v.check.to_string()).collect(),
        built: world.builds.requests().len() - requested,
        skipped: skipped.map(|r| r.build_reason.clone()).collect(),
    }
}

#[test]
fn a_replay_over_another_card_does_not_build_the_program_it_would_not_run() {
    let replayed = replay_card("cards/b.rs", true);
    assert!(replayed.ran.is_empty(), "{:?}", replayed.ran);
    assert_eq!(replayed.built, 0);
    assert_eq!(replayed.skipped, [Some("recheck".to_owned())]);
}

#[test]
fn a_replay_over_the_programs_own_source_builds_it_and_runs_the_card() {
    let replayed = replay_card("engine/lib.rs", true);
    assert_eq!(replayed.ran, ["card:a"]);
    assert!(replayed.built > 0);
    assert!(replayed.skipped.is_empty());
}

/// A new file may add a check, and a listing made from other files may lack one.
#[test]
fn a_replay_that_cannot_trust_the_newest_listing_builds_and_lists() {
    assert!(replay_card("cards/new.rs", true).built > 0);
    assert!(replay_card("cards/b.rs", false).built > 0);
}

/// Two trees that build a product from the same inputs repeat work. The record of the second
/// build says so, and the record of a build from changed inputs does not.
#[test]
fn a_build_that_another_tree_already_made_is_recorded_as_repeated() {
    use ignite_store::local::{builds, rows};
    for (other, reason) in [("same", "repeated-inputs"), ("changed", "recheck")] {
        let world = jsonl_world();
        let id = TreeId::new("tree-01").unwrap();
        for (tree, hash) in [("tree-01", "same"), ("tree-02", other)] {
            let row = rows::Build {
                tree: tree.to_owned(),
                product: "deps".to_owned(),
                packages: "[]".to_owned(),
                hash: hash.to_owned(),
                outcome: builds::HELD.to_owned(),
                output: None,
                updated_at: Timestamp::EPOCH.to_string(),
                built_commit: None,
            };
            builds::set(&world.checks.cache().conn(), &row).unwrap();
        }
        let (checks, tree) = world.checks.open(&world.ctx, &id).unwrap();
        let mut replay = options(false);
        replay.verb = "replay".to_owned();
        let who = execute::build_for(&replay, Some("unit"));
        let mut run = CheckRun::default();
        checks
            .build_products(&world.ctx, &tree, &["deps".into()], &[], &who, &mut run)
            .unwrap();
        let records = world.hub.stored_records();
        let build = records.iter().find(|r| r.verb == "build").unwrap();
        assert_eq!(build.build_reason.as_deref(), Some(reason));
    }
}
