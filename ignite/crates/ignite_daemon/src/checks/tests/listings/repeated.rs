//! The passes of one landing that run outside its gate, such as its replays, read the hub's
//! discovery signals once for the inputs a family is listed from.

use std::sync::atomic::{AtomicUsize, Ordering};

use ignite_core::score::shares::StageHistory;

use super::*;
use crate::checks::GateHistory;
use crate::land::env::{ChecksGate, GateTree, LandGate as _};

const STAGED: &str = "[family.unit]\nkind = \"regression\"\nadapter = \"jsonl\"\n\
                      platforms = \"any\"\nalways = true\nlist = \"lister --{stage}\"\n\
                      run = \"runner {checks}\"\ninputs = [\"src\"]\n";

#[test]
fn repeated_passes_of_a_landing_read_the_discovery_signals_and_listing_once() {
    let reads = Arc::new(AtomicUsize::new(0));
    let signals = Arc::new(Mutex::new(Some(StageHistory::default())));
    let history = FakeHistory {
        signals: signals.clone(),
        stage_reads: reads.clone(),
        ..FakeHistory::default()
    };
    let mut world = world(STAGED, &["src/a.py"], history);
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.into();
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let mut options = options(false);
    let ticket = TicketId::new("tk.7").unwrap();
    options.ticket = Some(ticket.clone());
    let pass = || {
        let verdicts = gate.run_checks(&world.ctx, &tree, &[name("unit:a")], &options);
        assert_eq!(verdicts[0].outcome, Outcome::Pass, "{verdicts:?}");
        (
            reads.load(Ordering::SeqCst),
            world.launcher.commands("lister").len(),
        )
    };
    let landing = Arc::new(GateHistory::default());
    gate.share_history(&ticket, &landing);

    assert_eq!(pass(), (1, 1));
    // Another landing's result reaches the record. This landing keeps what it read, so the
    // listing made from it still holds.
    *signals.lock().unwrap() = Some(StageHistory {
        failed_30d: ["unit:a".to_owned()].into(),
        ..StageHistory::default()
    });
    assert_eq!(pass(), (1, 1));

    // The tip moved within the family's inputs, so the signals and the listing are read anew.
    // A request that fails then is made again by the next pass.
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    *signals.lock().unwrap() = None;
    assert_eq!(pass(), (2, 2));
    *signals.lock().unwrap() = Some(StageHistory::default());
    assert_eq!(pass().0, 3);
    assert_eq!(pass().0, 3);

    // Once the landing ends, nothing of what it read is used.
    drop(landing);
    assert_eq!(pass().0, 4);
}

/// Runs `unit:a` in two trees at once: the second asks while the first's listing is held, and
/// waits for it. Returns both runs.
fn two_trees_at_once(world: &World) -> (CheckRun, CheckRun) {
    let gate = Arc::new(Gate::default());
    *world.launcher.held_list.lock().unwrap() = Some(("--legacy".to_owned(), gate.clone()));
    let run = |tree: &str| {
        let tree = TreeId::new(tree).unwrap();
        world
            .checks
            .run(&world.ctx, &tree, &[name("unit:a")], &options(false))
    };
    std::thread::scope(|scope| {
        let first = scope.spawn(|| run("tree-01"));
        while world.launcher.commands("lister").is_empty() && !first.is_finished() {
            std::thread::yield_now();
        }
        let second = scope.spawn(|| run("tree-02"));
        while world.checks.listing_flights.waiting.load(Ordering::SeqCst) == 0
            && !second.is_finished()
        {
            std::thread::yield_now();
        }
        gate.open();
        (first.join().unwrap(), second.join().unwrap())
    })
}

/// Two landings that asked for one listing before either had it each ran the `list` command.
#[test]
fn trees_that_ask_for_one_listing_at_once_share_its_enumeration() {
    let world = world(STAGED, &["src/a.py"], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.into();

    let (first, second) = two_trees_at_once(&world);

    assert!(first.passed(), "{first:?}");
    assert!(second.passed(), "{second:?}");
    assert_eq!(first.authoritative_listings, second.authoritative_listings);
    assert_eq!(world.launcher.commands("lister").len(), 1);

    // A changed input is another listing.
    *world.launcher.held_list.lock().unwrap() = None;
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    assert!(run(&world, &["unit:a"]).passed());
    assert_eq!(world.launcher.commands("lister").len(), 2);
}

#[test]
fn a_failed_shared_listing_reaches_both_callers() {
    let world = world(STAGED, &["src/a.py"], FakeHistory::default());
    *world.launcher.list_exit.lock().unwrap() = 1;

    let (first, second) = two_trees_at_once(&world);

    assert!(!first.passed(), "{first:?}");
    assert!(!second.passed(), "{second:?}");
    // The first caller's tries, and none of the second's own.
    assert_eq!(world.launcher.commands("lister").len(), TRIES as usize);
}

fn repair_family(name: &str, early: bool) -> String {
    format!(
        r#"
[family.{name}]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
early = {early}
inputs = ["src"]
list_inputs = ["src/a.py"]
gate_list_paths = ["src/**"]
list = "lister"
run = "runner {{checks}}"
"#
    )
}

fn repair_world() -> World {
    repair_world_with(&repair_family("unit", false))
}

fn repair_world_with(manifest: &str) -> World {
    let mut w = world(manifest, &["src/a.py"], FakeHistory::default());
    w.ctx.config.gate.zero_extra_builds = true;
    fs::create_dir_all(w.dir.join("src")).unwrap();
    fs::write(w.dir.join("src/a.py"), "original").unwrap();
    *w.launcher.listing.lock().unwrap() = r#"{"check":"unit:a"}"#.into();
    w
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".into(),
        class: Class::Land,
        stage: RunStage::Gate,
        ticket: Some("tk.7".parse().unwrap()),
        ..options(false)
    }
}

#[test]
fn a_repair_rechecks_the_failure_from_the_edited_files_then_runs_the_gate() {
    let w = repair_world();
    let tree = TreeId::new("tree-01").unwrap();
    w.launcher.script("unit:a", &[Some("fail"), Some("fail")]);
    let restart = || {
        daemon(
            &w,
            open_local(&local_file(&w)),
            FakeTrees::new(&w.dir, &["src/a.py"]),
        )
    };
    let refused = restart().gate(&w.ctx, &tree, &landing()).run;
    assert_eq!(refused.outcomes, [(name("unit:a"), Outcome::Fail)]);
    assert_eq!(refused.listings.len(), 1);
    let checks = restart();
    let gate = || checks.gate(&w.ctx, &tree, &landing()).run;
    let recheck = || checks.run_in_scope(&w.ctx, &tree, &[name("unit:a")], &landing());
    // A sibling affects the verdict but not the adapter's declared discovery inputs.
    w.git.set_object("src", Oid::new("c".repeat(40)).unwrap());
    w.git.set_tree_id(&w.dir, "repaired");
    let retry = recheck();
    assert_eq!(retry.outcomes, [(name("unit:a"), Outcome::Pass)]);
    assert!(retry.listings.is_empty());
    let full = gate();
    assert_eq!(full.outcomes, retry.outcomes);
    assert!(full.listings.is_empty());
    assert_eq!(w.launcher.commands("lister").len(), 1);
    assert!(checks.latest_listing("unit").is_none());
    assert!(w.hub.listing_keys().is_empty());

    fs::write(w.dir.join("src/a.py"), "edited").unwrap();
    w.git.set_object("src", Oid::new("b".repeat(40)).unwrap());
    let fresh = recheck();
    assert_eq!(fresh.outcomes, retry.outcomes);
    assert_eq!(fresh.listings.len(), 1);
    assert_eq!(gate().outcomes, fresh.outcomes);
    assert_eq!(w.launcher.commands("lister").len(), 3);
}

#[test]
fn a_recheck_needs_the_same_base_and_every_requested_name() {
    for moved in [false, true] {
        let w = repair_world();
        let tree = TreeId::new("tree-01").unwrap();
        assert!(w.checks.gate(&w.ctx, &tree, &landing()).run.passed());
        let mut wanted = vec![name("unit:a")];
        if moved {
            w.git.set_tip("staging", Commit::new("ba5e456").unwrap());
        } else {
            wanted.push(name("unit:b"));
        }
        *w.launcher.listing.lock().unwrap() =
            "{\"check\":\"unit:a\"}\n{\"check\":\"unit:b\"}".into();
        let retry = w.checks.run_in_scope(&w.ctx, &tree, &wanted, &landing());
        assert!(retry.passed(), "{retry:?}");
        assert_eq!(retry.outcomes.len(), wanted.len());
        assert_eq!(w.launcher.commands("lister").len(), 2);
    }
}

#[test]
fn failed_discovery_and_changed_check_sources_require_a_fresh_listing() {
    for failed in [true, false] {
        let w = repair_world();
        let tree = TreeId::new("tree-01").unwrap();
        *w.launcher.listing.lock().unwrap() = r#"{"check":"unit:a","inputs":["src"]}"#.into();
        *w.launcher.list_exit.lock().unwrap() = i32::from(failed);
        let first = w.checks.gate(&w.ctx, &tree, &landing()).run;
        assert_eq!(first.passed(), !failed, "{first:?}");
        *w.launcher.list_exit.lock().unwrap() = 0;
        if !failed {
            w.git.set_object("src", Oid::new("d".repeat(40)).unwrap());
        }
        let retry = w
            .checks
            .run_in_scope(&w.ctx, &tree, &[name("unit:a")], &landing());
        assert_eq!(retry.outcomes, [(name("unit:a"), Outcome::Pass)]);
        assert_eq!(retry.listings.len(), 1);
    }
}

#[test]
fn early_retry_reuses_edited_file_listings_and_rechecks_changed_dependencies() {
    let mut counts = Vec::new();
    // Cloud retries land directly. Fleet workers first run the suggested test.
    for pretest in [false, true] {
        let families = repair_family("unit", true) + &repair_family("style", true);
        let w = repair_world_with(&families);
        *w.launcher.listing.lock().unwrap() =
            "{\"check\":\"unit:a\"}\n{\"check\":\"style:a\"}".into();
        let tree = TreeId::new("tree-01").unwrap();
        let restart = || {
            daemon(
                &w,
                open_local(&local_file(&w)),
                FakeTrees::new(&w.dir, &["src/a.py"]),
            )
        };
        w.launcher.script("unit:a", &[Some("fail"), Some("fail")]);
        let refused = restart().gate(&w.ctx, &tree, &landing()).run;
        assert_eq!(refused.failures[0].check, name("unit:a"));
        w.launcher.runs.lock().unwrap().clear();

        // The repair changes both checks' inputs but leaves the edited file they list alone.
        w.git.set_object("src", Oid::new("c".repeat(40)).unwrap());
        w.git.set_tree_id(&w.dir, "repaired");
        if pretest {
            let command = crate::checks::verbs::rerun_command(&refused).unwrap();
            let request = Request {
                verb: "test".to_owned(),
                args: command
                    .split_whitespace()
                    .skip(2)
                    .map(str::to_owned)
                    .collect(),
                cwd: w.dir.join("sub"),
                session: None,
                wait_s: 1,
                pid: None,
            };
            let reply = TestVerb {
                checks: restart(),
                express: None,
            }
            .run(&w.ctx, &request);
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        }
        let checks = restart();
        let early = || {
            checks.run_early_for_recheck(
                &w.ctx,
                &tree,
                &landing(),
                &[],
                &crate::checks::Excused::new(),
            )
        };
        let repaired = early();
        assert!(repaired.passed(), "{repaired:?}");
        assert!(repaired.outcomes.contains(&(name("unit:a"), Outcome::Pass)));
        let full = checks.gate(&w.ctx, &tree, &landing()).run;
        assert!(full.passed(), "{full:?}");
        assert_eq!(full.outcomes.len(), 2);
        counts.push((
            w.launcher.commands("lister").len(),
            w.launcher.commands("runner").len(),
        ));

        // A later edit invalidates the pass even though the listing still matches.
        w.git.set_object("src", Oid::new("d".repeat(40)).unwrap());
        w.git.set_tree_id(&w.dir, "broken-again");
        w.launcher.script("unit:a", &[Some("fail"), Some("fail")]);
        assert_eq!(early().failures[0].check, name("unit:a"));
    }
    // Only the fleet's focused test needs a whole-family listing.
    assert_eq!(counts, [(0, 2), (1, 2)]);
}
