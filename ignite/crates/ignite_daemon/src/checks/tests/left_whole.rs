//! A cloud container never starts a listing that its hang limit would end.
//!
//! `unit` stands for a family whose listing plays every check, at the cost measured for the
//! game's recordings on 2026-12-23: 5,400 CPU seconds, on containers of 4 cores.

use super::*;
use crate::checks::TestVerb;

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
test_list_groups = ["groups", '{{"groups":["red","blue"],"reserved":["fixtures"]}}']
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
