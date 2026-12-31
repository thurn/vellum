//! Checks a change forces by name (`gate_inputs`): the landing gate runs them outside its CPU
//! limit and their family's share, and a replay runs them again when what landed since touches
//! them too (`gate_inputs_run_on_replay`). In these worlds `src/translator/**` is a program that many
//! tests of one large family read.

use ignite_core::traits::Builds;

use super::*;
use crate::land::both_sides::Sides;
use crate::land::env::{ChecksGate, GateTree, LandGate};

const MANIFEST: &str = r#"
[product.interpreter]
build = "build-interpreter"
inputs = ["lock"]
outputs = ["out"]

[family.py]
stage = "gate"
cpu_minutes = 1.0
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["interpreter"]
list = "lister"
run = "runner {checks}"
inputs = ["lock"]
"#;

const NAMED: &str = r#"gate_skip_under = ["src"]
gate_inputs_run_on_replay = true
gate_inputs = { "py:tests/test_phase" = ["src/translator/**"] }
"#;

const READER: &str = "src/translator/costs.py";
const OTHER_READER: &str = "src/translator/words.py";
const ELSEWHERE: &str = "cli/main.py";
const TRIGGER: &str = "src/translator/config.py";

/// A tree that never built the interpreter, and a priced gate with no CPU left for any check it may choose, for a change to `changed`. No
/// translator test has a record. `named` says whether the manifest forces the translator's tests.
fn landing(changed: &[&str], named: bool) -> World {
    let manifest = format!("{MANIFEST}{}", if named { NAMED } else { "" });
    let mut history = FakeHistory::default();
    let area = ignite_core::inputs::area(ELSEWHERE, &CrateGraph::default()).to_string();
    let caught = CheckStats {
        last_result: None,
        check: name("py:tests/test_cli::reads"),
        family: "py".into(),
        state: CheckState::On,
        areas: vec![AreaStats {
            area,
            runs: 20,
            failures: 10,
        }],
        median_cost: Some(5.0),
        unit: "instructions".into(),
    };
    let py = CheckStatsReply {
        startup_billions: None,
        startup_cpu_s: None,
        family: "py".into(),
        family_rate: 0.01,
        runs: None,
        checks: vec![caught],
    };
    history.replies.insert("py".to_owned(), py);
    let mut w = world(&manifest, changed, history);
    w.ctx.config.candidate.enabled = true;
    w.ctx.config.gate.family_shares = true;
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.config.gate.total_cpu_minutes = 0;
    let tracked = ["lock", READER, OTHER_READER, ELSEWHERE, TRIGGER];
    for path in tracked.into_iter().chain(["src/translator", "cli"]) {
        w.git.set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    let mut trees = FakeTrees::new(&w.dir, changed);
    trees.tracked = tracked.map(str::to_owned).to_vec();
    w.checks = daemon(&w, ignite_store::local::open_in_memory().unwrap(), trees);
    *w.launcher.listing.lock().unwrap() = [
        r#"{"check": "py:tests/test_phase_costs::reads", "inputs": ["src/translator/costs.py"]}"#,
        r#"{"check": "py:tests/test_phase_all::reads", "inputs": ["src/translator/costs.py", "src/translator/words.py"]}"#,
        r#"{"check": "py:tests/test_cli::reads", "inputs": ["src/translator/costs.py", "cli/main.py"]}"#,
    ]
    .join("\n");
    w
}

fn gate(w: &World) -> Vec<String> {
    let tree = TreeId::new("tree-01").unwrap();
    let mut land = options(false);
    land.verb = "land".to_owned();
    land.class = Class::Land;
    land.stage = RunStage::Gate;
    let gated = w.checks.gate(&w.ctx, &tree, &land);
    assert!(gated.run.passed(), "{gated:?}");
    let ran = gated.run.outcomes.iter();
    let mut names: Vec<_> = ran.map(|(check, _)| check.to_string()).collect();
    names.sort_unstable();
    names
}

#[test]
fn a_named_check_with_no_record_runs_although_the_gate_has_no_cpu_left() {
    assert!(gate(&landing(&[READER], false)).is_empty());
    assert_eq!(
        gate(&landing(&[READER], true)),
        [
            "py:tests/test_phase_all::reads",
            "py:tests/test_phase_costs::reads"
        ]
    );
}

#[test]
fn a_change_to_no_named_path_selects_what_it_did_without_the_names() {
    let plan = |named| {
        let mut w = landing(&[ELSEWHERE], named);
        // With CPU to spend, the gate chooses the one check that reads the file by its score.
        w.ctx.config.gate.total_cpu_minutes = 12;
        w.ctx.config.gate.threshold = 0.0;
        w.builds
            .ensure(&TreeId::new("tree-01").unwrap(), "interpreter", &[]);
        gate(&w)
    };
    assert_eq!(plan(true), ["py:tests/test_cli::reads"]);
    assert_eq!(plan(true), plan(false));
    assert!(gate(&landing(&[ELSEWHERE], true)).is_empty());
}

/// What a replay of a change to `change` runs of the family over commits that edited `landed`.
fn replayed(change: &str, landed: &str) -> Vec<String> {
    replayed_linting(change, landed, &[])
}

/// [`replayed`], where the replay merged text that the `linted` families have to pass.
fn replayed_linting(change: &str, landed: &str, linted: &[&str]) -> Vec<String> {
    let w = landing(&[change], true);
    let gate = ChecksGate {
        checks: w.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: w.dir.clone(),
    };
    let sides = Sides {
        change: vec![change.to_owned()],
        landed: vec![landed.to_owned()],
        linted: linted.iter().map(|family| (*family).to_owned()).collect(),
        ..Sides::default()
    };
    let mut families = gate.replayed_gate_families(&sides.change);
    families.extend(sides.linted.iter().cloned());
    families.dedup();
    if families.is_empty() {
        return Vec::new();
    }
    let mut replay = options(false);
    replay.verb = "replay".to_owned();
    gate.run_checks_and_families(&w.ctx, &tree, &[], &families, Some(&sides), &replay)
        .iter()
        .map(|verdict| verdict.check.to_string())
        .collect()
}

#[test]
fn a_replay_runs_the_named_checks_that_both_sides_touch() {
    assert_eq!(
        replayed(READER, OTHER_READER),
        ["py:tests/test_phase_all::reads"]
    );
    // `test_cli` reads both files here, but the change does not name it.
    assert!(replayed(READER, ELSEWHERE).is_empty());
    // A change that touches no path of `gate_inputs` replays nothing of the family.
    assert!(replayed(ELSEWHERE, READER).is_empty());
}

/// The landing asks a lint family for a verdict on merged text, so the family cannot lose its
/// checks for want of a gate input, as a formatting check with none did.
#[test]
fn a_lint_family_replays_what_both_sides_touch_with_no_gate_input() {
    assert_eq!(
        replayed_linting(ELSEWHERE, ELSEWHERE, &["py"]),
        ["py:tests/test_cli::reads"]
    );
    assert!(replayed(ELSEWHERE, ELSEWHERE).is_empty());
}

#[test]
fn a_named_trigger_outside_the_listing_still_counts_on_the_change_side_of_replay() {
    let w = landing(&[TRIGGER], true);
    assert_eq!(
        gate(&w),
        [
            "py:tests/test_phase_all::reads",
            "py:tests/test_phase_costs::reads"
        ]
    );
    assert_eq!(w.launcher.commands("lister").len(), 1);
    assert!(
        w.builds
            .requests()
            .iter()
            .any(|(_, product, _)| product == "interpreter")
    );
    assert_eq!(
        replayed(TRIGGER, OTHER_READER),
        ["py:tests/test_phase_all::reads"]
    );
    assert!(replayed(TRIGGER, ELSEWHERE).is_empty());
}

/// Gates a change to `change`, lands an edit of `landed` beside it, and replays the change over
/// that edit with the interpreter out of date. Returns the checks that ran, how many times the
/// interpreter was built and how many times the family was listed.
fn replayed_after_gate(change: &str, landed: &str) -> (Vec<String>, usize, usize) {
    let w = landing(&[change], true);
    gate(&w);
    let tree = TreeId::new("tree-01").unwrap();
    let gated = Commit::new("9a7ed00").unwrap();
    let old = Oid::new("a".repeat(40)).unwrap();
    let dir = landed.rsplit_once('/').unwrap().0;
    for path in [landed, dir] {
        w.git.set_object_at(&gated, path, old.clone());
        w.git.set_object(path, Oid::new("b".repeat(40)).unwrap());
    }
    let stale = ignite_core::traits::BuildResult::Built {
        usage: Usage::default(),
        units: vec![],
    };
    w.builds.script_once(&tree, "interpreter", stale);
    let builds = |w: &World| {
        let records = w.hub.stored_records();
        records.iter().filter(|r| r.verb == "build").count()
    };
    let (built, listed) = (builds(&w), w.launcher.commands("lister").len());
    let sides = Sides {
        change: vec![change.to_owned()],
        landed: vec![landed.to_owned()],
        gated: Some(gated),
        ..Sides::default()
    };
    let gate = ChecksGate {
        checks: w.checks.clone(),
    };
    let at = GateTree {
        tree,
        path: w.dir.clone(),
    };
    let mut replay = options(false);
    replay.verb = "replay".to_owned();
    let families = ["py".to_owned()];
    let ran = gate
        .run_checks_and_families(&w.ctx, &at, &[], &families, Some(&sides), &replay)
        .iter()
        .map(|verdict| verdict.check.to_string())
        .collect();
    (
        ran,
        builds(&w) - built,
        w.launcher.commands("lister").len() - listed,
    )
}

/// The replay built the interpreter to list the family, and then ran none of its checks.
#[test]
fn a_replay_that_selects_no_named_check_builds_and_lists_nothing() {
    assert_eq!(replayed_after_gate(READER, ELSEWHERE), (vec![], 0, 0));
}

#[test]
fn a_replay_over_an_input_of_a_named_check_builds_once_and_runs_it() {
    assert_eq!(
        replayed_after_gate(READER, OTHER_READER),
        (vec!["py:tests/test_phase_all::reads".to_owned()], 1, 1)
    );
}
