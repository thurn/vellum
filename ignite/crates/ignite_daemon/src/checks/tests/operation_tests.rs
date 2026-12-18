//! Command records and durable recovery across the ticket's separate verbs.

use super::*;
use crate::land::env::{ChecksGate, LandGate};
use ignite_core::traits::BuildResult;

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
            green: None,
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
