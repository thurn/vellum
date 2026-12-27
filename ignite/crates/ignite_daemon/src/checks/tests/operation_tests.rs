//! Command records and durable recovery across the ticket's separate verbs.

use super::*;
use crate::land::env::{ChecksGate, LandGate};
use ignite_core::traits::BuildResult;

#[path = "landing_overhead.rs"]
mod landing_overhead;

fn ticket_options(verb: &str) -> RunOptions {
    RunOptions {
        verb: verb.into(),
        class: if matches!(verb, "land" | "replay") {
            Class::Land
        } else {
            Class::Agent
        },
        session: Some("session_one".parse().unwrap()),
        ticket: Some("tk.1".parse().unwrap()),
        ..options(false)
    }
}

#[test]
fn a_restarted_daemon_keeps_gate_failures_and_the_same_operation_through_replay() {
    let manifest = MANIFEST
        .split("[family.rs]")
        .next()
        .unwrap()
        .replace("kind =", "always = true\nkind =");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.to_string();
    let path = world.dir.join("daemon.sqlite");
    let open = || {
        daemon(
            &world,
            ignite_store::local::open(&path).unwrap(),
            FakeTrees::new(&world.dir, &["src/a.py"]),
        )
    };
    let tree = TreeId::new("tree-01").unwrap();
    let check = name("unit:a");
    let selected = std::slice::from_ref(&check);
    let first = open();
    world
        .launcher
        .script("unit:a", &[Some("fail"), Some("fail")]);
    let gate = first.gate(&world.ctx, &tree, &ticket_options("check"));
    assert!(!gate.run.passed(), "{gate:?}");
    drop(first);
    let checks = open();
    let landing = ChecksGate {
        checks: checks.clone(),
    };
    let options = ticket_options("land");
    assert_eq!(landing.gate_history(&options, &[], &[]), selected);
    for verb in ["test", "land", "replay"] {
        let mut run = ticket_options(verb);
        run.rerun = true;
        assert!(checks.run(&world.ctx, &tree, selected, &run).passed());
    }
    let records = world.hub.stored_records();
    let first = records
        .iter()
        .find(|r| r.verb == "check")
        .unwrap()
        .operation_id
        .as_deref()
        .unwrap();
    assert_eq!(first.len(), 36);
    for verb in ["test", "land", "replay"] {
        let record = records.iter().find(|r| r.verb == verb).unwrap();
        assert_eq!(record.operation_id.as_deref(), Some(first));
    }
    assert_eq!(landing.gate_history(&options, &[], &[]), selected);
    assert!(landing.gate_history(&options, &[], selected).is_empty());
    let mut next = options;
    next.session = Some("session_two".parse().unwrap());
    assert_ne!(
        checks
            .cache()
            .operation_id(next.ticket.as_ref(), next.session.as_ref())
            .as_deref(),
        Some(first)
    );
}

#[test]
fn the_planner_records_each_cause_of_a_build() {
    let manifest = MANIFEST.replace("make deps", "cargo check --workspace");
    let world = world(&manifest, &["src/main.rs"], FakeHistory::default());
    let id = TreeId::new("tree-01").unwrap();
    let mut tree = world.checks.open(&world.ctx, &id).unwrap().1;
    tree.graph.packages.push(ignite_core::inputs::Package {
        name: "edited".into(),
        dir: "src".into(),
        target_dirs: vec![],
        dep_dirs: vec![],
        runtime_dep_dirs: vec![],
        root: String::new(),
        workspace: String::new(),
    });
    for (verb, packages, reason) in [
        ("check", vec!["edited".into()], "edited-package"),
        ("check", vec![], "workspace-typecheck"),
        ("land", vec!["dependent".into()], "downstream-check"),
        ("replay", vec![], "recheck"),
        ("tip", vec![], "tip-candidate"),
        ("audit", vec![], "audit"),
    ] {
        let mut run = ticket_options(verb);
        if verb == "tip" {
            run.class = Class::Tip;
            run.ticket = None;
            run.session = None;
        }
        if verb == "audit" {
            run = crate::idle::audit_options();
        }
        let who = execute::build_for(&run, Some("unit"));
        world.builds.script(
            &id,
            "deps",
            BuildResult::Built {
                usage: Usage::default(),
                units: vec![],
            },
        );
        world
            .checks
            .build_products(
                &world.ctx,
                &tree,
                &["deps".into()],
                &packages,
                &who,
                &mut CheckRun::default(),
            )
            .unwrap();
        let records = world.hub.stored_records();
        let last = records.last().unwrap();
        assert_eq!(last.verb, "build");
        assert_eq!(last.build_reason.as_deref(), Some(reason));
        assert!(!reason.is_empty());
        assert_eq!(last.build_for.as_deref(), Some("unit"));
        if !matches!(verb, "audit" | "tip") {
            assert!(last.operation_id.is_some());
            assert_eq!(last.operation_id, records[0].operation_id);
        }
    }
}

#[test]
fn candidate_recovery_counts_actual_tip_runs_and_builds_but_no_cached_replay() {
    use ignite_core::tipround::shared::{Command, Policy};
    use ignite_store::hub::{candidate_round, incidents, records};
    let mut world = jsonl_world();
    let now = world.ctx.clock.now();
    let started = now.plus_seconds(-10.0);
    let tip = Commit::new("abc1234").unwrap();
    let mut conn = ignite_store::hub::open_in_memory().unwrap();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.candidate.revert_first = true;
    world.ctx.config.candidate.landings = 1;
    world
        .ctx
        .config
        .candidate
        .canonical_hosts
        .insert(Os::Linux, "local".into());
    candidate_round::publish(&conn, &Policy::from_config(&world.ctx.config)).unwrap();
    candidate_round::accept(&conn, &tip, started, false).unwrap();
    candidate_round::apply(
        &mut conn,
        &Command::Poll {
            master: "aaaa".parse().unwrap(),
            staging: tip.clone(),
            history: vec![tip.clone()],
            platform: Os::Linux,
            built: None,
            revert: false,
        },
        started,
    )
    .unwrap();
    let id = TreeId::new("tree-01").unwrap();
    world.builds.script(
        &id,
        "deps",
        BuildResult::Built {
            usage: Usage::default(),
            units: vec![],
        },
    );
    let opts = RunOptions {
        verb: "tip".into(),
        class: Class::Tip,
        stage: RunStage::TipBefore,
        ..options(false)
    };
    for _ in 0..2 {
        assert!(
            world
                .checks
                .run(&world.ctx, &id, &[name("unit:a")], &opts)
                .passed()
        );
    }
    let produced = world.hub.stored_records();
    let issue = incidents::current(&conn).unwrap().unwrap();
    let mut cached = produced
        .iter()
        .find(|r| r.verb == "cached")
        .unwrap()
        .clone();
    // An older writer may have supplied both fields on a cache hit.
    cached.commit = Some(tip.clone());
    cached.outcome = Some(Outcome::Pass);
    cached.at = now.plus_seconds(1.0);
    records::insert(&mut conn, &[cached]).unwrap();
    let checked = now.plus_seconds(2.0);
    assert!(
        incidents::observe_results(&conn, &mut issue.clone(), checked)
            .unwrap()
            .is_none()
    );
    for verb in ["tip", "build"] {
        let real = produced
            .iter()
            .find(|r| r.verb == verb && r.commit.as_ref() == Some(&tip))
            .unwrap();
        assert_eq!(real.outcome, Some(Outcome::Pass));
        records::insert(&mut conn, std::slice::from_ref(real)).unwrap();
        assert_eq!(
            incidents::observe_results(&conn, &mut issue.clone(), checked).unwrap(),
            Some(now)
        );
        conn.execute("DELETE FROM records", []).unwrap();
    }
}

#[test]
#[should_panic(expected = "has no build_reason")]
fn a_build_record_without_a_reason_is_rejected() {
    let world = world(MANIFEST, &["src/main.rs"], FakeHistory::default());
    let id = TreeId::new("tree-01").unwrap();
    let tree = world.checks.open(&world.ctx, &id).unwrap().1;
    let options = ticket_options("check");
    world.checks.record(
        &world.ctx,
        &tree,
        "deps",
        &options,
        &Usage::default(),
        "build",
        false,
        None,
        None,
        Vec::new(),
    );
}

/// A landing whose every check already passed at its inputs builds nothing to list them. The
/// listing reads a product of its own (`list_needs`), whose inputs the change moved after the
/// family was last listed, so the family's listing is not kept and listing it afresh would
/// build that product first. The family's newest listing still holds, and every check in it is
/// a cache hit, so the gate takes the checks from it and neither builds nor lists.
#[test]
fn a_landing_whose_checks_are_all_cached_builds_nothing_to_list_them() {
    let manifest = r#"
[product.deps]
build = "make deps"
inputs = ["src"]
outputs = ["out"]

[product.lister]
build = "make lister"
inputs = ["tools"]
outputs = ["bin"]

[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["deps"]
list_needs = ["lister"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]
"#;
    let world = world(manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    world
        .git
        .set_object("tools", Oid::new("b".repeat(40)).unwrap());
    let tree = TreeId::new("tree-01").unwrap();
    let first = world
        .checks
        .gate(&world.ctx, &tree, &ticket_options("land"));
    assert!(first.run.passed(), "{first:?}");
    assert_eq!(first.run.outcomes.len(), 2, "{first:?}");
    // The listing's own product changes, and is no longer current in the tree.
    world
        .git
        .set_object("tools", Oid::new("c".repeat(40)).unwrap());
    world.builds.script(
        &tree,
        "lister",
        BuildResult::Built {
            usage: Usage::default(),
            units: vec![],
        },
    );
    let builds = world.builds.requests().len();
    let launched = world.launcher.runs.lock().unwrap().len();
    let recorded = world.hub.stored_records().len();
    let second = world
        .checks
        .gate(&world.ctx, &tree, &ticket_options("land"));
    assert!(second.run.passed(), "{second:?}");
    assert_eq!(second.run.outcomes.len(), 2, "{second:?}");
    assert_eq!(
        world.builds.requests()[builds..],
        [],
        "no product was built for checks the cache answers"
    );
    assert_eq!(
        world.launcher.runs.lock().unwrap().len(),
        launched,
        "the family was neither listed nor run again"
    );
    assert!(
        !world.hub.stored_records()[recorded..]
            .iter()
            .any(|r| r.verb == "build")
    );
}

/// The manifest of the tests below: family `unit` is listed by a product of its own
/// (`lister`), whose inputs a test moves so that listing the family afresh would build it.
const LISTED_BY_A_PRODUCT: &str = r#"
[product.deps]
build = "make deps"
inputs = ["src"]
outputs = ["out"]

[product.lister]
build = "make lister"
inputs = ["tools"]
outputs = ["bin"]

[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["deps"]
list_needs = ["lister"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]
"#;

/// A world whose family `unit` lists `unit:a` and `unit:b`, both already passed by an agent's
/// `ignite check`, after which the listing's own product moved so that it is no longer current.
fn passed_then_lister_moved() -> (World, TreeId) {
    let world = world(LISTED_BY_A_PRODUCT, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    world
        .git
        .set_object("tools", Oid::new("b".repeat(40)).unwrap());
    let tree = TreeId::new("tree-01").unwrap();
    let first = world
        .checks
        .gate(&world.ctx, &tree, &ticket_options("check"));
    assert!(first.run.passed(), "{first:?}");
    assert_eq!(first.run.outcomes.len(), 2, "{first:?}");
    world
        .git
        .set_object("tools", Oid::new("c".repeat(40)).unwrap());
    world.builds.script(
        &tree,
        "lister",
        BuildResult::Built {
            usage: Usage::default(),
            units: vec![],
        },
    );
    (world, tree)
}

/// What a command did after the setup: the products it asked to build, how many commands it
/// launched, and the records it sent.
fn after(
    world: &World,
    run: impl FnOnce(),
) -> (Vec<String>, usize, Vec<ignite_core::protocol::hub::Record>) {
    let builds = world.builds.requests().len();
    let launched = world.launcher.runs.lock().unwrap().len();
    let recorded = world.hub.stored_records().len();
    run();
    let built = world.builds.requests()[builds..]
        .iter()
        .map(|(_, product, _)| product.clone())
        .collect();
    let launched = world.launcher.runs.lock().unwrap().len() - launched;
    (
        built,
        launched,
        world.hub.stored_records()[recorded..].to_vec(),
    )
}

/// An agent's `ignite check` whose every check already passed at its inputs builds nothing to
/// list them, as the landing gate does, and records the build it left out as `build-skipped`
/// with the reason it would have had, so the build report can count the saving.
#[test]
fn an_agent_check_whose_checks_are_all_cached_builds_nothing_to_list_them() {
    let (world, tree) = passed_then_lister_moved();
    let (built, launched, records) = after(&world, || {
        let second = world
            .checks
            .gate(&world.ctx, &tree, &ticket_options("check"));
        assert!(second.run.passed(), "{second:?}");
        assert_eq!(second.run.outcomes.len(), 2, "{second:?}");
    });
    assert_eq!(built, Vec::<String>::new(), "nothing was built");
    assert_eq!(launched, 0, "the family was neither listed nor run");
    assert!(!records.iter().any(|r| r.verb == "build"));
    let skipped: Vec<_> = records
        .iter()
        .filter(|r| r.verb == "build-skipped")
        .map(|r| {
            (
                r.family.as_deref(),
                r.build_reason.as_deref(),
                r.build_for.as_deref(),
                r.class,
            )
        })
        .collect();
    assert_eq!(
        skipped,
        [(
            Some("lister"),
            Some("downstream-check"),
            Some("unit"),
            Class::Agent
        )]
    );
}

/// `ignite test` of checks that all passed at their inputs takes them from the family's newest
/// listing and builds nothing. A named check that listing lacks may be new, so naming one lists
/// the family afresh, building what the listing needs.
#[test]
fn ignite_test_of_cached_checks_builds_nothing_unless_one_may_be_new() {
    let (world, tree) = passed_then_lister_moved();
    let a = name("unit:a");
    let (built, launched, records) = after(&world, || {
        let run = world.checks.run(
            &world.ctx,
            &tree,
            std::slice::from_ref(&a),
            &ticket_options("test"),
        );
        assert!(run.passed(), "{run:?}");
        assert_eq!(run.outcomes.len(), 1, "{run:?}");
    });
    assert_eq!(built, Vec::<String>::new(), "nothing was built");
    assert_eq!(launched, 0, "the family was neither listed nor run");
    assert_eq!(
        records.iter().filter(|r| r.verb == "build-skipped").count(),
        1
    );
    let new = [a, name("unit:c")];
    let (built, _, _) = after(&world, || {
        world
            .checks
            .run(&world.ctx, &tree, &new, &ticket_options("test"));
    });
    assert!(built.contains(&"lister".to_owned()), "{built:?}");
}

/// A tip round whose family misses its kept listing (for example after a shared listing
/// product moves) skips building that `tip-candidate` product when the newest listing's
/// sources still match and every runnable check already has a fresh passing verdict. It
/// records `build-skipped` with `tip-candidate` and keeps the listing under the new key so
/// peer platforms reading foreign listings do not wait on a build.
#[test]
fn a_tip_round_whose_checks_are_all_cached_skips_tip_candidate_listing_builds() {
    let manifest = LISTED_BY_A_PRODUCT.replace("\"tools\"", "\"game_rules\"");
    let world = world(&manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    world
        .git
        .set_object("game_rules", Oid::new("b".repeat(40)).unwrap());
    let tree = TreeId::new("tree-01").unwrap();
    let first = world
        .checks
        .gate(&world.ctx, &tree, &ticket_options("check"));
    assert!(first.run.passed(), "{first:?}");
    world
        .git
        .set_object("game_rules", Oid::new("c".repeat(40)).unwrap());
    world.builds.script(
        &tree,
        "lister",
        BuildResult::Built {
            usage: Usage::default(),
            units: vec![],
        },
    );
    let mut set = None;
    let (built, launched, records) = after(&world, || {
        set = Some(world.checks.regression_checks(&world.ctx, &tree).unwrap());
    });
    let set = set.unwrap();
    assert_eq!(built, Vec::<String>::new(), "nothing was built");
    assert_eq!(launched, 0, "the family was neither listed nor run");
    assert!(set.unlisted.is_empty(), "{:?}", set.unlisted);
    let listed: Vec<_> = set.checks.iter().map(|c| c.check.as_str()).collect();
    assert_eq!(listed, ["unit:a", "unit:b"]);
    let skipped: Vec<_> = records
        .iter()
        .filter(|r| r.verb == "build-skipped")
        .map(|r| {
            (
                r.family.as_deref(),
                r.build_reason.as_deref(),
                r.build_for.as_deref(),
                r.class,
            )
        })
        .collect();
    assert_eq!(
        skipped,
        [(
            Some("lister"),
            Some("tip-candidate"),
            Some("unit"),
            Class::Tip
        )]
    );

    // The listing was kept under the tree's new listing key, so a second tip round hits the
    // kept listing directly without even recording another skipped build.
    let (built_again, launched_again, records_again) = after(&world, || {
        let again = world.checks.regression_checks(&world.ctx, &tree).unwrap();
        assert_eq!(again.checks.len(), 2);
    });
    assert!(built_again.is_empty());
    assert_eq!(launched_again, 0);
    assert!(
        !records_again.iter().any(|r| r.verb == "build-skipped"),
        "kept listing should serve directly: {records_again:?}"
    );
}

/// In a release train round, skipping a listing build must never drop an affected check or an
/// unaccounted-for witness: when a check's inputs change (uncached) or a required witness is
/// absent from the newest listing, `ignite_daemon` builds the listing product and lists afresh.
#[test]
fn a_train_round_rebuilds_when_a_check_is_uncached_or_witness_is_missing() {
    for missing in [true, false] {
        let (mut world, tree) = passed_then_lister_moved();
        enable_train(&mut world);
        let mut witnesses = std::collections::BTreeSet::new();
        if missing {
            witnesses.insert(name("unit:c"));
        } else {
            world
                .git
                .set_object("src", Oid::new("d".repeat(40)).unwrap());
        }
        let (built, launched, _) = after(&world, || {
            world
                .checks
                .regression_with_witnesses(
                    &world.ctx,
                    &tree,
                    crate::tip::ListingPhase::All,
                    &witnesses,
                    &std::collections::BTreeSet::new(),
                )
                .unwrap();
        });
        assert!(built.contains(&"lister".to_owned()), "{built:?}");
        assert!(launched > 0, "missing witness = {missing}");
    }
}

fn enable_train(world: &mut World) {
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.train.enabled = true;
    world.ctx.config.machine.get_mut("local").unwrap().os = Some(Os::Macos);
    world.hub.set_open_regressions(Vec::new());
}

/// A second tree edits a check's own file, which leaves the family listing key alone.
/// Each round starts with a fresh process sharing only the local database and hub.
#[test]
fn a_cached_sweep_recovers_its_listing_after_another_tree_replaced_it() {
    let manifest = LISTED_BY_A_PRODUCT.replace("\"tools\"", "\"game_rules\"");
    let mut w = world(&manifest, &[], FakeHistory::default());
    enable_train(&mut w);
    w.git
        .set_object("game_rules", Oid::new("b".repeat(40)).unwrap());
    let sweep = |tree: &str, version: &str, database: &str| {
        let oid = Oid::new(version.repeat(40)).unwrap();
        w.git.set_object("data", oid.clone());
        w.git.set_object("data/core.json", oid);
        *w.launcher.listing.lock().unwrap() =
            format!(r#"{{"check":"unit:{version}","inputs":["data/core.json"]}}"#);
        let db = ignite_store::local::open(&w.dir.join(database)).unwrap();
        let checks = daemon(&w, db, FakeTrees::new(&w.dir, &[]));
        let tree = TreeId::new(tree).unwrap();
        let set = checks.regression_checks(&w.ctx, &tree).unwrap();
        assert!(set.unlisted.is_empty());
        let keys: Vec<_> = set.checks.into_iter().map(|c| c.key).collect();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].check, name(&format!("unit:{version}")));
        keys
    };
    let first = sweep("tree-01", "a", "local.sqlite");
    assert_eq!(w.hub.listing_keys().len(), 1);
    assert!(run(&w, &["unit:a"]).passed());
    let hits = w.hub.lookup(&first).unwrap();
    assert_eq!(hits[0].as_ref().unwrap().outcome, Outcome::Pass);
    assert_ne!(sweep("tree-02", "b", "local.sqlite"), first);
    assert_eq!(w.hub.listing_keys().len(), 1);

    // Both runners start from the second tree's listing. Only the local database
    // has the version it replaced. The other runner reads the hub's copy.
    let counts = |tree, db| {
        let (built, listed, _) = after(&w, || assert_eq!(sweep(tree, "a", db), first));
        (built.len(), listed)
    };
    assert_eq!(counts("tree-03", "other.sqlite"), (1, 1));
    assert_eq!(counts("tree-04", "local.sqlite"), (0, 0));
}

/// For a family whose checks carry a `digest` derived from `digest_inputs`, a tip round skips
/// building its listing product when `digest_inputs` did not change and every check is cached,
/// and rebuilds and lists afresh as soon as a file in `digest_inputs` changes.
#[test]
fn a_tip_round_rebuilds_digested_family_when_digest_inputs_change() {
    let manifest = r#"
[product.lister]
build = "make lister"
inputs = ["tools"]
outputs = ["out-lister"]

[product.deps]
build = "make deps"
inputs = ["src"]
outputs = ["out-deps"]

[family.ui]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
needs = ["deps"]
list_needs = ["lister"]
digest_inputs = ["data/core.json"]
list = "lister"
run = "runner {checks}"
inputs = ["src"]
"#;
    let world = world(manifest, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"ui:a\", \"digest\": \"d1\"}\n".to_owned();
    world
        .git
        .set_object("tools", Oid::new("1".repeat(40)).unwrap());
    world
        .git
        .set_object("data/core.json", Oid::new("2".repeat(40)).unwrap());
    let tree = TreeId::new("tree-01").unwrap();
    let first = world
        .checks
        .gate(&world.ctx, &tree, &ticket_options("check"));
    assert!(first.run.passed(), "{first:?}");

    // Move `tools` (the listing product) while leaving `digest_inputs` untouched -> skip build.
    world
        .git
        .set_object("tools", Oid::new("3".repeat(40)).unwrap());
    world.builds.script(
        &tree,
        "lister",
        BuildResult::Built {
            usage: Usage::default(),
            units: vec![],
        },
    );
    let (built, launched, _) = after(&world, || {
        let set = world.checks.regression_checks(&world.ctx, &tree).unwrap();
        assert_eq!(set.checks.len(), 1);
    });
    assert!(
        built.is_empty(),
        "unchanged digest_inputs should skip: {built:?}"
    );
    assert_eq!(launched, 0);

    // Now edit `data/core.json` (in `digest_inputs`) and move `tools` again -> must rebuild.
    world
        .git
        .set_object("data/core.json", Oid::new("4".repeat(40)).unwrap());
    world
        .git
        .set_object("tools", Oid::new("5".repeat(40)).unwrap());
    world.builds.script(
        &tree,
        "lister",
        BuildResult::Built {
            usage: Usage::default(),
            units: vec![],
        },
    );
    let (built, launched, _) = after(&world, || {
        let set = world.checks.regression_checks(&world.ctx, &tree).unwrap();
        assert_eq!(set.checks.len(), 1);
    });
    assert!(
        built.contains(&"lister".to_owned()),
        "changed digest_inputs must rebuild: {built:?}"
    );
    assert!(launched > 0);
}

/// A switched-off (`CheckState::Off`) check that a tip round will not run does not force the
/// round to build the family's listing product when every runnable check is already cached.
#[test]
fn a_tip_round_ignores_switched_off_checks_when_deciding_to_skip_listing_builds() {
    let mut history = FakeHistory::default();
    history.replies.insert(
        "unit".into(),
        CheckStatsReply {
            startup_billions: None,
            startup_cpu_s: None,
            family: "unit".into(),
            family_rate: 0.0,
            runs: None,
            checks: vec![CheckStats {
                check: name("unit:b"),
                family: "unit".into(),
                state: CheckState::Off,
                last_result: None,
                areas: Vec::new(),
                median_cost: None,
                unit: "instructions".into(),
            }],
        },
    );
    let world = world(LISTED_BY_A_PRODUCT, &["src/a.py"], history);
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\"}\n{\"check\": \"unit:b\"}\n".to_owned();
    world
        .git
        .set_object("tools", Oid::new("b".repeat(40)).unwrap());
    let tree = TreeId::new("tree-01").unwrap();
    // Run only `unit:a` (and populate the newest listing); `unit:b` stays uncached and Off.
    let run_a = world.checks.run(
        &world.ctx,
        &tree,
        &[name("unit:a")],
        &ticket_options("test"),
    );
    assert!(run_a.passed(), "{run_a:?}");

    world
        .git
        .set_object("tools", Oid::new("c".repeat(40)).unwrap());
    world.builds.script(
        &tree,
        "lister",
        BuildResult::Built {
            usage: Usage::default(),
            units: vec![],
        },
    );
    let (built, launched, _) = after(&world, || {
        let set = world.checks.regression_checks(&world.ctx, &tree).unwrap();
        let runnable: Vec<_> = set.checks.iter().map(|c| c.check.as_str()).collect();
        assert_eq!(runnable, ["unit:a"]);
    });
    assert!(
        built.is_empty(),
        "off check must not force a build: {built:?}"
    );
    assert_eq!(launched, 0);
}
