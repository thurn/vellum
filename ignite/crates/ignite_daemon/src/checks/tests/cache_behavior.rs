//! Running and caching listed checks against the fake hub.

use super::*;

#[test]
fn a_family_reads_the_tree_once_to_hash_all_its_checks() {
    // Reading the tree runs git; one reading per check made a round of thousands of checks
    // take most of an hour.
    let world = jsonl_world();
    let tree = world
        .checks
        .open(&world.ctx, &TreeId::new("tree-01").unwrap())
        .unwrap()
        .1;
    let before = world.git.object_id_calls();
    let mut probe = CheckRun::default();
    let prepared = world
        .checks
        .prepare(&world.ctx, &tree, &["unit"], &options(false), &mut probe);
    assert!(prepared[0].keyed.len() >= 2, "{}", prepared[0].keyed.len());
    // One reading for the family's listing hash, one for every check's key.
    assert_eq!(world.git.object_id_calls() - before, 2);
}

/// A tip round runs a family in batches of a few dozen checks. Listing and keying the whole
/// family again for each batch spent most of a round between commands; the batches now run
/// from one listing, and a batch the claim refuses is skipped.
#[test]
fn batches_of_one_family_run_from_one_listing() {
    let world = jsonl_world();
    let tree = TreeId::new("tree-01").unwrap();
    let batches = vec![
        (0, vec![name("unit:a")]),
        (1, vec![name("unit:b")]),
        (2, vec![name("unit:a")]),
    ];
    let claim = |batch: u32| batch != 2;
    let (run, ran) = world.checks.run_batches(
        &world.ctx,
        &tree,
        "unit",
        &batches,
        &options(false),
        &super::BatchCallbacks {
            pair: None,
            claim: &claim,
            failed: &|_| {},
            stop: None,
            passed: &|_| {},
        },
    );
    assert_eq!(ran, 2);
    assert!(run.passed(), "{:?}", run.failures);
    assert_eq!(run.outcomes.len(), 2);
    assert_eq!(world.launcher.commands("lister").len(), 1);
    assert_eq!(world.launcher.commands("runner").len(), 2);
}

#[test]
fn a_cached_pass_runs_nothing_and_builds_nothing() {
    let world = jsonl_world();
    let first = run(&world, &["unit:a", "unit:b"]);
    assert!(first.passed());
    assert_eq!((first.ran, first.from_cache), (2, 0));
    assert_eq!(world.launcher.commands("runner").len(), 1);
    let second = run(&world, &["unit:a", "unit:b"]);
    assert!(second.passed());
    assert_eq!((second.ran, second.from_cache), (0, 2));
    assert_eq!(world.launcher.commands("runner").len(), 1, "nothing ran");
    // `list` asks for the products it needs, which are current, so nothing builds.
    assert!(second.builds.is_empty(), "nothing was built");
    let records = world.hub.stored_records();
    let last = records.last().unwrap();
    assert_eq!((last.verb.as_str(), last.wall_s), ("cached", 0.0));
    assert_eq!(last.family.as_deref(), Some("unit"));
}

/// A check marked `unkeyed` read something its input hash does not cover, so a result stored
/// under that hash would answer for trees where what it read is different.
#[test]
fn an_unkeyed_result_counts_for_its_run_and_is_not_stored() {
    let world = jsonl_world();
    world
        .launcher
        .script("unit:a", &[Some("unkeyed-pass"), Some("pass")]);
    let first = run(&world, &["unit:a", "unit:b"]);
    assert!(first.passed(), "{first:?}");
    assert_eq!(outcome(&first, "unit:a"), Outcome::Pass);
    assert_eq!(cached(&world, "unit:a"), None);
    assert_eq!(cached(&world, "unit:b"), Some(Outcome::Pass));

    let second = run(&world, &["unit:a", "unit:b"]);
    assert_eq!((second.ran, second.from_cache), (1, 1));
    assert_eq!(cached(&world, "unit:a"), Some(Outcome::Pass), "not marked");
    let runners = world.launcher.commands("runner");
    assert_eq!(
        runners,
        [vec!["runner", "unit:a", "unit:b"], vec!["runner", "unit:a"]]
    );
    let runs = world.launcher.runs.lock().unwrap();
    let told = ("IGNITE_UNKEYED_RESULTS".to_owned(), "1".to_owned());
    assert!(
        runs.iter()
            .filter(|s| s.args[0] == "runner")
            .all(|s| s.env.contains(&told)),
        "each command is told that the mark is known"
    );
}

#[test]
fn a_failure_with_an_unkeyed_try_is_reported_and_not_stored() {
    let world = jsonl_world();
    // Only the first of the two tries is marked.
    world
        .launcher
        .script("unit:a", &[Some("unkeyed-fail"), Some("fail")]);
    let failed = run(&world, &["unit:a"]);
    assert_eq!(outcome(&failed, "unit:a"), Outcome::Fail);
    assert_eq!(cached(&world, "unit:a"), None);
    assert_eq!(run(&world, &["unit:a"]).ran, 1);
}

#[test]
fn a_changed_digest_misses_the_cache_and_list_is_told_the_base() {
    let world = jsonl_world();
    let listing = |digest: &str| {
        *world.launcher.listing.lock().unwrap() =
            format!("{{\"check\": \"unit:a\", \"digest\": \"{digest}\"}}\n");
    };
    listing("d1");
    assert_eq!(run(&world, &["unit:a"]).ran, 1);
    assert_eq!(
        run(&world, &["unit:a"]).from_cache,
        1,
        "the same digest is a hit"
    );
    listing("d2");
    assert_eq!(run(&world, &["unit:a"]).ran, 1, "a new digest runs again");
    let runs = world.launcher.runs.lock().unwrap();
    let list = runs.iter().find(|s| s.args[0] == "lister").unwrap();
    let base = ("IGNITE_BASE".to_owned(), "ba5e123".to_owned());
    assert!(
        list.env.contains(&base),
        "list sees the base its digest covers"
    );
}

#[test]
fn a_failure_then_a_pass_is_flaky_and_passes() {
    let world = jsonl_world();
    world
        .launcher
        .script("unit:b", &[Some("fail"), Some("pass")]);
    let run = run(&world, &["unit:a", "unit:b"]);
    assert!(run.passed());
    assert_eq!(outcome(&run, "unit:a"), Outcome::Pass);
    assert_eq!(outcome(&run, "unit:b"), Outcome::Flaky);
    let runner = world.launcher.commands("runner");
    assert_eq!(runner.len(), 2);
    assert_eq!(runner[1][1..], ["unit:b"], "only the failure runs again");
    let flaky = world.hub.flaky_reports();
    assert_eq!(flaky.len(), 1);
    assert_eq!(flaky[0].check.as_str(), "unit:b");
    assert!(
        !flaky[0].command.is_empty() && !flaky[0].always,
        "the report names the command the check failed in"
    );
    assert_eq!(
        cached(&world, "unit:b"),
        None,
        "a flaky result is not cached"
    );
}

#[test]
fn a_failure_twice_is_a_failure_and_is_cached() {
    let world = jsonl_world();
    world
        .launcher
        .script("unit:b", &[Some("fail"), Some("fail")]);
    let run = run(&world, &["unit:a", "unit:b"]);
    assert!(!run.passed());
    assert_eq!(outcome(&run, "unit:b"), Outcome::Fail);
    assert_eq!(run.failures[0].at.as_deref(), Some("src/a.py:3"));
    assert_eq!(cached(&world, "unit:b"), Some(Outcome::Fail));
}

#[test]
fn only_the_unbuilt_check_runs_again_when_its_sibling_passed() {
    let world = jsonl_world();
    world
        .launcher
        .script("unit:b", &[Some("build-failed"), Some("pass")]);
    let checks = ["unit:a", "unit:b"];
    let first = run(&world, &checks);
    assert_eq!(outcome(&first, "unit:b"), Outcome::Incomplete);
    assert_eq!(cached(&world, "unit:b"), None);
    assert_eq!(cached(&world, "unit:a"), Some(Outcome::Pass));

    assert!(run(&world, &checks).passed());
    let commands = world.launcher.commands("runner");
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[1][1..], ["unit:b"]);
}

#[test]
fn a_missing_report_is_incomplete_after_three_tries_and_never_cached() {
    let world = jsonl_world();
    world.launcher.script("unit:b", &[None, None, None]);
    let run = run(&world, &["unit:a", "unit:b"]);
    assert!(!run.passed());
    assert_eq!(outcome(&run, "unit:a"), Outcome::Pass);
    assert_eq!(outcome(&run, "unit:b"), Outcome::Incomplete);
    assert_eq!(world.launcher.commands("runner").len(), 3);
    assert_eq!(run.failures[0].reason, Some(IncompleteReason::Unreported));
    assert_eq!(cached(&world, "unit:b"), None);
    assert_eq!(cached(&world, "unit:a"), Some(Outcome::Pass));
}

#[test]
fn a_failing_list_leaves_the_family_incomplete() {
    let world = jsonl_world();
    *world.launcher.list_exit.lock().unwrap() = 1;
    let run = run(&world, &["unit:a"]);
    assert!(!run.passed());
    assert_eq!(run.incomplete_families.len(), 1);
    assert_eq!(world.launcher.commands("lister").len(), 3);
    assert!(world.launcher.commands("runner").is_empty());
}

#[test]
fn with_the_hub_down_checks_run_from_the_local_copy() {
    let world = jsonl_world();
    run(&world, &["unit:a"]);
    world.hub.set_unreachable(true);
    let again = run(&world, &["unit:a", "unit:b"]);
    assert_eq!(outcome(&again, "unit:a"), Outcome::Pass);
    assert_eq!(outcome(&again, "unit:b"), Outcome::Pass);
    assert_eq!((again.from_cache, again.ran), (1, 1));
    let kinds: Vec<String> = world
        .checks
        .cache()
        .queued()
        .into_iter()
        .map(|(kind, _)| kind)
        .collect();
    assert!(kinds.contains(&"result".to_owned()));
    assert!(kinds.contains(&"record".to_owned()));
}

/// A benchmark check failed after 17 minutes. Its second run waited 58 minutes for the machine's
/// one benchmark guest, and then printed the count the first run had stored.
#[test]
fn a_recorded_failure_never_queues_for_its_resource_again() {
    let manifest = "[family.guest]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
         platforms = \"any\"\nneeds = []\nlist = \"lister\"\nrun = \"runner {checks}\"\n\
         inputs = [\"src\"]\nresources = [\"vm\"]\n";
    let mut world = world(manifest, &[], FakeHistory::default());
    if let Some(machine) = world.ctx.config.machine.get_mut("local") {
        machine.resources.insert("vm".to_owned(), 1);
    }
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"guest:a\"}".to_owned();
    world.launcher.script("guest:a", &[Some("recorded")]);

    let first = run(&world, &["guest:a"]);
    assert_eq!(outcome(&first, "guest:a"), Outcome::Fail);
    assert_eq!(world.launcher.commands("runner").len(), 1);

    let commands = world.launcher.runs.lock().unwrap().len();
    let second = run(&world, &["guest:a"]);
    assert_eq!(outcome(&second, "guest:a"), Outcome::Fail);
    assert_eq!((second.ran, second.from_cache), (0, 1));
    assert_eq!(
        world.launcher.runs.lock().unwrap().len(),
        commands,
        "nothing asked for the resource"
    );
}

#[test]
fn an_unkeyed_train_pass_reports_incomplete_inputs_for_repair() {
    let mut world = jsonl_world();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.launcher.script("unit:a", &[Some("unkeyed-pass")]);
    let run = world.checks.run(
        &world.ctx,
        &TreeId::new("tree-01").unwrap(),
        &[name("unit:a"), name("unit:b")],
        &RunOptions {
            class: Class::Tip,
            stage: RunStage::TipBefore,
            ..options(false)
        },
    );
    assert_eq!(outcome(&run, "unit:a"), Outcome::Incomplete);
    assert_eq!(run.failures[0].reason, Some(IncompleteReason::InvalidEntry));
    assert_eq!(cached(&world, "unit:a"), None);
    assert!(!run.input_hashes.contains_key(&name("unit:a")));
    assert_eq!(outcome(&run, "unit:b"), Outcome::Pass);
    assert!(run.input_hashes.contains_key(&name("unit:b")));
}

/// Stubs the release family's `cargo nextest` commands for `ScriptLauncher`,
/// returning literal input paths declared in the manifest so the fake repo tracks them.
fn release_family_for_fake_launcher(manifest: &mut Manifest) -> Vec<String> {
    let release = manifest.families.get_mut("ignite").unwrap();
    assert_eq!(
        release.family.adapter,
        ignite_core::manifest::Adapter::Nextest
    );
    let extra_inputs = release
        .family
        .inputs
        .iter()
        .filter_map(|input| match input {
            ignite_core::manifest::InputPattern::Path(path) if !path.contains('*') => {
                Some(path.clone())
            }
            _ => None,
        })
        .collect();
    // ScriptLauncher stubs `cargo nextest` directly instead of running a wrapper
    // script from the repository. Keep the manifest's real inputs and build needs.
    release.family.list = Some("cargo nextest list {packages}".into());
    release.family.run = Some("cargo nextest run {packages}".into());
    extra_inputs
}

/// Use the release declaration from this checkout. One daemon test reads
/// the repository policy and the other uses a temporary repository.
#[test]
fn a_release_retry_runs_only_the_tests_that_read_the_changed_file() {
    use crate::land::env::{ChecksGate, GateTree, LandGate as _};

    let mut world = world("", &[], FakeHistory::default());
    world.ctx.config.repository.release_family = Some("ignite".into());
    let settings = &mut Arc::get_mut(&mut world.checks).unwrap().settings;
    settings.manifest = super::repository_platforms::repository_manifest();
    let extra_inputs = release_family_for_fake_launcher(&mut settings.manifest);
    let mut trees = FakeTrees::new(&world.dir, &[]);
    trees
        .graph
        .add_workspace(
            r#"{"packages":[{"name":"ignite_daemon","dependencies":[],
            "manifest_path":"/repo/ignite/crates/ignite_daemon/Cargo.toml"}],
            "workspace_root":"/repo/ignite"}"#,
            "/repo",
        )
        .unwrap();
    let oid = |c: char| Oid::new(c.to_string().repeat(40)).unwrap();
    for path in [
        ".cargo/config.toml",
        "ignite/.config/nextest.toml",
        "ignite/crates/ignite_daemon/Cargo.toml",
        "ignite/crates/ignite_daemon/src/lib.rs",
        "ignite.toml",
        ".gitignore",
        "ignite/.cargo/config.toml",
    ]
    .into_iter()
    .map(str::to_owned)
    .chain(extra_inputs)
    {
        if !trees.tracked.contains(&path) {
            trees.tracked.push(path.clone());
            world.git.set_object(&path, oid('a'));
        }
    }
    world
        .git
        .set_object("ignite/crates/ignite_daemon", oid('a'));
    world.git.set_object("ignite/.config", oid('a'));
    *world.launcher.listing.lock().unwrap() = serde_json::json!({
        "rust-suites": {"ignite_daemon": {
            "binary-id": "ignite_daemon", "binary-name": "ignite_daemon",
            "package-name": "ignite_daemon",
            "testcases": {
                "policy": {"ignored": false, "filter-match": {"status": "matches"}},
                "other": {"ignored": false, "filter-match": {"status": "matches"}}
            }
        }}
    })
    .to_string();
    *world.launcher.nextest_reads.lock().unwrap() = "ignite_daemon\tpolicy\tignite.toml\n".into();
    *world.launcher.nextest_run.lock().unwrap() =
        r#"{"type":"test","event":"ok","name":"ignite_daemon::ignite_daemon$policy"}
{"type":"test","event":"ok","name":"ignite_daemon::ignite_daemon$other"}"#
            .into();
    let gate = ChecksGate {
        checks: daemon(
            &world,
            ignite_store::local::open_in_memory().unwrap(),
            trees,
        ),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let history = Arc::default();
    let options = RunOptions {
        class: Class::Land,
        stage: RunStage::Gate,
        verb: "land".into(),
        ..options(false)
    };
    let commands = || {
        world
            .launcher
            .commands("cargo")
            .iter()
            .filter(|args| args[2] == "run")
            .count()
    };
    let pass = || {
        let before = commands();
        let run = gate.run_family(&world.ctx, &tree, "ignite", &options, &history);
        assert!(run.passed(), "{run:?}");
        assert_eq!(run.passed_keys.len(), 2, "{run:?}");
        (commands() - before, run.ran, run.from_cache)
    };
    let first = pass();
    world.git.set_object(".gitignore", oid('b'));
    let unrelated = pass();
    world.git.set_object("ignite.toml", oid('c'));
    let policy = pass();
    world.git.set_object("ignite/.cargo/config.toml", oid('d'));
    let build = pass();
    assert_eq!(
        [first, unrelated, policy, build],
        [(1, 2, 0), (0, 0, 2), (1, 1, 1), (1, 2, 0)]
    );
}
