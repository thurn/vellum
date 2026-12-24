//! A cloud container never starts a listing that its hang limit would end, and no landing or
//! `ignite check` starts one that costs more than a whole gate may spend.
//!
//! `unit` stands for a family whose listing plays every check, at the cost measured for the
//! game's recordings on 2026-12-23: 5,400 CPU seconds, on containers of 4 cores.

use super::*;
use crate::checks::TestVerb;
use ignite_core::protocol::hub::OpenRegression;

const HEAVY: u32 = 5400;

fn container(list_cpu_seconds: u32, changed: &[&str]) -> World {
    let manifest = format!(
        r#"
[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
inputs = ["src"]
digest_inputs = ["src"]
list = "lister"
run = "runner {{checks}}"
list_cpu_seconds = {list_cpu_seconds}
gate_list_paths = ["src/cards/*.py"]
list_groups = ["groups", '{{"groups":["red","blue"],"reserved":["fixtures"]}}']
"#
    );
    let mut w = world(&manifest, changed, FakeHistory::default());
    fs::create_dir_all(w.dir.join("src/cards")).unwrap();
    fs::write(w.dir.join("src/cards/red.py"), "red").unwrap();
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.machine = MachineId::new("cloud-cse_1").unwrap();
    w.ctx.config.pool.cloud = Some(
        serde_json::from_value(serde_json::json!({
            "launcher": "local", "environment": "env_1", "launch_tier": "light",
            "repository": "https://example.invalid/repo", "cores": 4,
        }))
        .unwrap(),
    );
    *w.launcher.listing.lock().unwrap() = r#"{"check":"unit:red/play/a","digest":"1"}"#.into();
    w
}

fn tree() -> TreeId {
    TreeId::new("tree-01").unwrap()
}

fn landing() -> RunOptions {
    RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        ..options(false)
    }
}

/// The gate that restores full coverage asks for every family whole.
#[test]
fn a_gate_in_a_container_leaves_a_listing_it_cannot_finish_to_the_tip() {
    let mut w = container(HEAVY, &["src/words.txt"]);
    w.ctx.config.gate.zero_extra_builds = false;
    let gated = w.checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert!(w.launcher.commands("lister").is_empty());
    // The landing reads `cold_families` for what it leaves to tip verification.
    assert_eq!(gated.run.cold_families, ["unit"]);
    let lines = crate::checks::verbs::render(&crate::checks::gate::gate_lines(&gated));
    assert!(lines.contains("unit not listed"), "{lines}");
    assert!(lines.contains("tip verification runs them all"), "{lines}");
}

#[test]
fn a_gate_in_a_container_still_lists_the_files_the_change_edits() {
    let w = container(HEAVY, &["src/cards/red.py"]);
    let gated = w.checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert_eq!(w.launcher.commands("lister").len(), 1);
    assert!(gated.run.left_whole.is_empty());
}

#[test]
fn a_listing_that_fits_a_container_or_runs_on_a_fleet_machine_is_made() {
    // 1,400 CPU seconds on 4 cores are well inside half of the 30-minute limit.
    let fits = container(1400, &[]);
    let mut fleet = container(HEAVY, &[]);
    fleet.ctx.machine = MachineId::new("m-1").unwrap();
    for w in [fits, fleet] {
        let mut run = CheckRun::default();
        let listed = w
            .checks
            .prepare(&w.ctx, &with_tree(&w), &["unit"], &options(false), &mut run);
        assert_eq!(listed.len(), 1, "{run:?}");
        assert_eq!(w.launcher.commands("lister"), [["lister"]]);
        assert!(run.left_whole.is_empty());
    }
}

/// A release train lists in the `tip` class on the fleet's machines, whole.
#[test]
fn the_tip_still_lists_the_whole_family() {
    let mut w = container(HEAVY, &[]);
    w.ctx.machine = MachineId::new("m-1").unwrap();
    let set = w.checks.regression_checks(&w.ctx, &tree()).unwrap();
    assert!(set.unlisted.is_empty(), "{:?}", set.unlisted);
    assert_eq!(set.checks.len(), 1);
    assert_eq!(w.launcher.commands("lister"), [["lister"]]);
}

#[test]
fn a_test_in_a_container_runs_a_named_group_and_refuses_the_whole_family() {
    let w = container(HEAVY, &[]);
    let verb = TestVerb {
        checks: w.checks.clone(),
        express: None,
    };
    let whole = verb.run(&w.ctx, &super::named::test_request(&w, &["unit:*play*"]));
    assert_eq!(whole.exit, Exit::Usage, "{}", whole.text);
    assert!(whole.text.contains("unit not listed"), "{}", whole.text);
    assert!(w.launcher.commands("lister").is_empty());

    let named = verb.run(
        &w.ctx,
        &super::named::test_request(&w, &["unit:red/play/a"]),
    );
    assert_eq!(named.exit, Exit::Success, "{}", named.text);
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);
}

/// The index of the groups can fail, and the whole listing was then the fallback.
#[test]
fn a_failed_group_listing_does_not_fall_back_to_the_whole_family() {
    let w = container(HEAVY, &[]);
    *w.launcher.list_exit.lock().unwrap() = 1;
    let result = run(&w, &["unit:red/play/a"]);
    assert_eq!(result.left_whole, ["unit"]);
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);
}

/// A landing compares a failed check with its base by the check's name.
#[test]
fn a_landing_in_a_container_runs_a_named_check_through_its_group() {
    let w = container(HEAVY, &[]);
    let result = w
        .checks
        .run(&w.ctx, &tree(), &[name("unit:red/play/a")], &landing());
    assert!(result.passed(), "{result:?}");
    assert_eq!(w.launcher.commands("lister"), [["lister", "red"]]);
}

fn with_tree(w: &World) -> crate::checks::OpenTree {
    w.checks.open(&w.ctx, &tree()).unwrap().1
}

/// [`container`] on a fleet machine, whose gates may spend 12 CPU minutes in all.
fn fleet(changed: &[&str]) -> World {
    let mut w = container(HEAVY, changed);
    w.ctx.machine = MachineId::new("m-1").unwrap();
    w.ctx.config.gate.total_cpu_minutes = 12;
    w
}

fn checking() -> RunOptions {
    RunOptions {
        verb: "check".to_owned(),
        ..options(false)
    }
}

/// The `IGNITE_GATE_PATHS` of each listing command.
fn listed_paths(w: &World) -> Vec<Option<String>> {
    let runs = w.launcher.runs.lock().unwrap();
    runs.iter()
        .filter(|spec| spec.args[0] == "lister")
        .map(|spec| {
            let paths = spec.env.iter().find(|(k, _)| k == "IGNITE_GATE_PATHS");
            paths.map(|(_, v)| v.clone())
        })
        .collect()
}

/// `src/rules.rs` stands for a crate that every check of the family plays through.
#[test]
fn a_fleet_gate_of_a_change_that_edits_no_card_lists_nothing() {
    for options in [landing(), checking()] {
        for full_coverage in [false, true] {
            let mut w = fleet(&["src/rules.rs"]);
            w.ctx.config.gate.zero_extra_builds = !full_coverage;
            let gated = w.checks.gate(&w.ctx, &tree(), &options);
            assert!(gated.run.passed(), "{:?}", gated.run);
            assert!(w.launcher.commands("lister").is_empty());
            if full_coverage {
                assert_eq!(gated.run.left_whole, ["unit"]);
            }
        }
    }
}

/// A deletion, a repaired regression and full coverage each asked for the whole listing.
#[test]
fn a_fleet_gate_lists_the_edited_cards_and_the_card_of_the_check_it_repairs() {
    for options in [landing(), checking()] {
        for full_coverage in [false, true] {
            let mut w = fleet(&["src/cards/red.py"]);
            w.ctx.config.gate.zero_extra_builds = !full_coverage;
            let ticket: TicketId = "ABCD".parse().unwrap();
            w.hub.set_open_regressions(vec![OpenRegression {
                check: name("unit:blue/play/b"),
                ticket: ticket.clone(),
                off: false,
                retiring: false,
            }]);
            *w.launcher.listing.lock().unwrap() = concat!(
                r#"{"check":"unit:red/play/a","digest":"1"}"#,
                "\n",
                r#"{"check":"unit:blue/play/b","digest":"2"}"#
            )
            .into();
            let options = RunOptions {
                ticket: Some(ticket),
                ..options.clone()
            };
            let gated = w.checks.gate(&w.ctx, &tree(), &options);
            assert!(gated.run.passed(), "{:?}", gated.run);
            assert_eq!(w.launcher.commands("lister"), [["lister", "blue"]]);
            let red = r#"["src/cards/red.py"]"#.to_owned();
            assert_eq!(listed_paths(&w), [Some(red)]);
            assert_eq!(outcome(&gated.run, "unit:blue/play/b"), Outcome::Pass);
        }
    }
}

#[test]
fn a_fleet_gate_that_deletes_a_card_lists_the_other_cards_it_edits() {
    let w = fleet(&["src/cards/red.py", "src/cards/gone.py"]);
    let mut trees = FakeTrees::new(&w.dir, &["src/cards/red.py", "src/cards/gone.py"]);
    trees.deleted.push("src/cards/gone.py".to_owned());
    let checks = daemon(&w, ignite_store::local::open_in_memory().unwrap(), trees);
    let gated = checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert_eq!(
        listed_paths(&w),
        [Some(r#"["src/cards/red.py"]"#.to_owned())]
    );
}

/// A listing of the edited cards says nothing of the others: their last results stand, and no
/// one takes them for passed now or for deleted.
#[test]
fn a_check_a_partial_listing_leaves_out_keeps_its_verdict() {
    let w = fleet(&["src/cards/red.py"]);
    let red = r#"{"check":"unit:red/play/a","digest":"1"}"#;
    let blue = r#"{"check":"unit:blue/play/b","digest":"2"}"#;
    *w.launcher.listing.lock().unwrap() = format!("{red}\n{blue}");
    let whole = RunOptions {
        verb: "tip".to_owned(),
        class: Class::Tip,
        stage: RunStage::TipBefore,
        ..options(false)
    };
    let both = [name("unit:red/play/a"), name("unit:blue/play/b")];
    assert_eq!(w.checks.run(&w.ctx, &tree(), &both, &whole).ran, 2);

    // An engine edit gives the family a new listing key.
    w.git.set_object("src", Oid::new("b".repeat(40)).unwrap());
    *w.launcher.listing.lock().unwrap() = red.replace('1', "3");
    let gated = w.checks.gate(&w.ctx, &tree(), &landing());
    assert!(gated.run.passed(), "{:?}", gated.run);
    assert_eq!(w.launcher.commands("lister").len(), 2);
    let judged = |check: &CheckName| check.as_str() == "unit:blue/play/b";
    assert!(!gated.run.outcomes.iter().any(|(check, _)| judged(check)));
    assert!(!gated.run.authoritative_listings.contains_key("unit"));
    assert_eq!(w.checks.latest_listing("unit").unwrap().checks.len(), 2);
    assert_eq!(w.hub.listing_keys().len(), 1);

    // `src` is an input of the checks here, so their results are found again at its old content.
    w.git.set_object("src", Oid::new("a".repeat(40)).unwrap());
    let after = w.checks.run(&w.ctx, &tree(), &both[1..], &whole);
    assert_eq!((after.ran, after.from_cache), (0, 1), "{after:?}");
}

#[test]
fn a_fleet_machine_lists_the_whole_family_for_a_test_and_to_confirm_a_deletion() {
    let w = fleet(&[]);
    let verb = TestVerb {
        checks: w.checks.clone(),
        express: None,
    };
    let reply = verb.run(&w.ctx, &super::named::test_request(&w, &["unit:*"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(w.launcher.commands("lister"), [["lister"]]);

    let w = fleet(&[]);
    let families = ["unit".to_owned()];
    let run = w
        .checks
        .verify_held(&w.ctx, &tree(), &[], &families, &landing());
    assert!(run.authoritative_listings.contains_key("unit"), "{run:?}");
    assert_eq!(w.launcher.commands("lister"), [["lister"]]);
}
