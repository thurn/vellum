//! A check that a change forces by name (`gate_inputs`) can run through a program that other
//! checks of the change need, instead of being a test in a package that nothing else in the gate
//! needs. Vellum forced one test of a test package for every edit to a card file. A gate that built
//! the package linked the card registry a second time, and one that built only the packages the
//! change edits never ran the test.

use ignite_core::protocol::hub::RunStage;

use super::*;

const CARD: &str = "rust/crates/bolt/src/bolt.rs";
const LIBRARY: &str = "rust/crates/cards/src/library/sweeps.rs";
const PROPS: &str = "rust/crates/shared/src/props.rs";
const ROOM: &str = "rust/crates/menu/src/room.rs";

const PATHS: &str = r#"["rust/crates/bolt/**", "rust/crates/cards/src/library/**", "rust/crates/shared/src/props.rs"]"#;
const NAMES_TEST: &str = "rust:cards_tests::names";
const NAMES: &str = "scenes:names";
const ROOM_TEST: &str = "rust:menu::room";

/// `cards` holds the registry of `bolt`, the package of one card, and `cards_tests` its tests.
const METADATA: &str = r#"{"packages": [
    {"name": "shared", "manifest_path": "/repo/rust/crates/shared/Cargo.toml", "dependencies": []},
    {"name": "bolt", "manifest_path": "/repo/rust/crates/bolt/Cargo.toml",
     "dependencies": [{"name": "shared", "kind": null, "path": "/repo/rust/crates/shared"}]},
    {"name": "cards", "manifest_path": "/repo/rust/crates/cards/Cargo.toml",
     "dependencies": [{"name": "bolt", "kind": null, "path": "/repo/rust/crates/bolt"}]},
    {"name": "cards_tests", "manifest_path": "/repo/rust/crates/cards_tests/Cargo.toml",
     "dependencies": [{"name": "cards", "kind": "dev", "path": "/repo/rust/crates/cards"}]},
    {"name": "menu", "manifest_path": "/repo/rust/crates/menu/Cargo.toml", "dependencies": []}],
    "workspace_root": "/repo/rust"}"#;

/// The families, with the names checked by the program when `through_program`, else by the test
/// in `cards_tests`. An edit to the room forces a test of `menu` in both.
fn manifest(through_program: bool) -> String {
    let (test, check) = if through_program {
        (
            String::new(),
            format!("gate_inputs = {{ \"{NAMES}\" = {PATHS} }}"),
        )
    } else {
        (format!("\"{NAMES_TEST}\" = {PATHS}, "), String::new())
    };
    format!(
        r#"
[product.rust-tests]
build = "cargo build --tests {{packages}}"
dir = "rust"
inputs = ["crate-closure", "rust/Cargo.toml"]
outputs = ["rust/target"]

[product.program]
build = "cargo build --bin program"
dir = "rust"
inputs = ["crate:cards", "rust/Cargo.toml"]
outputs = ["rust/target"]

[family.rust]
kind = "regression"
adapter = "nextest"
platforms = ["macos"]
needs = ["rust-tests"]
list_needs = ["rust-tests"]
list = "cargo nextest list {{packages}}"
run = "cargo nextest run {{packages}}"
inputs = ["crate-closure", "rust/Cargo.toml"]
cpu_minutes = 1.0
gate_inputs_direct_nextest = true
gate_inputs = {{ {test}"{ROOM_TEST}" = ["{ROOM}"] }}

[family.scenes]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
needs = ["program"]
list = 'groups {{"check":"{NAMES}"}}'
run = "runner {{checks}}"
inputs = ["rust/Cargo.toml"]
cpu_minutes = 1.0
{check}
"#
    )
}

/// A landing that changes `changed`, through a gate with no CPU left for any check it may choose.
fn landing(changed: &[&str], through_program: bool) -> World {
    let mut w = world(&manifest(through_program), &[], FakeHistory::default());
    w.ctx.config.candidate.enabled = true;
    w.ctx.config.gate.zero_extra_builds = true;
    w.ctx.config.gate.family_shares = true;
    w.ctx.config.gate.total_cpu_minutes = 0;
    let mut trees = FakeTrees::new(&w.dir, changed);
    trees.graph.add_workspace(METADATA, "/repo").unwrap();
    trees.tracked = [
        "rust/Cargo.lock",
        "rust/Cargo.toml",
        CARD,
        LIBRARY,
        PROPS,
        ROOM,
    ]
    .map(str::to_owned)
    .to_vec();
    let packages: Vec<_> = (trees.graph.packages.iter())
        .map(|package| package.dir.clone())
        .collect();
    for path in trees.tracked.iter().chain(&packages) {
        w.git.set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    w.checks = daemon(&w, ignite_store::local::open_in_memory().unwrap(), trees);
    let suite = |package: &str, test: &str| {
        serde_json::json!({
            "binary-id": package, "binary-name": package, "package-name": package,
            "testcases": {test: {"ignored": false, "filter-match": {"status": "matches"}}}
        })
    };
    *w.launcher.listing.lock().unwrap() = serde_json::json!({"rust-suites": {
        "cards_tests": suite("cards_tests", "names"), "menu": suite("menu", "room")
    }})
    .to_string();
    *w.launcher.nextest_run.lock().unwrap() = [("cards_tests", "names"), ("menu", "room")]
        .map(|(package, test)| {
            format!(
                "{{\"type\":\"test\",\"event\":\"ok\",\"name\":\"{package}::{package}${test}\"}}\n"
            )
        })
        .concat();
    w
}

fn land(w: &World) -> GateRun {
    let mut land = options(false);
    land.verb = "land".to_owned();
    land.class = Class::Land;
    land.stage = RunStage::Gate;
    w.checks
        .gate(&w.ctx, &TreeId::new("tree-01").unwrap(), &land)
}

fn ran(gated: &GateRun) -> BTreeSet<&str> {
    let ran = gated.run.outcomes.iter();
    ran.map(|(check, _)| check.as_str()).collect()
}

/// Each product the landing asked for, with the packages it asked for.
fn requested(w: &World) -> BTreeMap<String, BTreeSet<String>> {
    let mut products: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, product, packages) in w.builds.requests() {
        products.entry(product).or_default().extend(packages);
    }
    products
}

/// The gate builds only the package of the edited card, so a forced test of another package is left
/// to the tip. The program's check runs, and nothing asks for the registry's tests.
#[test]
fn a_card_edit_checks_names_through_the_program_without_the_registrys_tests() {
    let through_test = landing(&[CARD], false);
    let gated = land(&through_test);
    assert!(ran(&gated).is_empty(), "{gated:?}");

    let through_program = landing(&[CARD], true);
    let gated = land(&through_program);
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(ran(&gated), BTreeSet::from([NAMES]), "{gated:?}");
    let requested = requested(&through_program);
    assert!(requested.contains_key("program"), "{requested:?}");
    assert_eq!(requested["rust-tests"], BTreeSet::from(["bolt".to_owned()]));
}

#[test]
fn every_path_that_can_break_a_name_runs_the_check_and_its_failure_refuses_the_landing() {
    for path in [CARD, LIBRARY, PROPS] {
        let w = landing(&[path], true);
        w.launcher.script(NAMES, &[Some("fail"), Some("fail")]);
        let gated = land(&w);
        assert_eq!(ran(&gated), BTreeSet::from([NAMES]), "{path}: {gated:?}");
        assert!(!gated.run.passed(), "{path}: {gated:?}");
    }
    let elsewhere = landing(&[ROOM], true);
    assert_eq!(ran(&land(&elsewhere)), BTreeSet::from([ROOM_TEST]));
    assert!(!requested(&elsewhere).contains_key("program"));
}

#[test]
fn a_mixed_change_still_builds_and_runs_the_other_forced_test() {
    let w = landing(&[CARD, ROOM], true);
    let gated = land(&w);
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(ran(&gated), BTreeSet::from([NAMES, ROOM_TEST]), "{gated:?}");
    let requested = requested(&w);
    assert!(requested.contains_key("program"), "{requested:?}");
    let tests = &requested["rust-tests"];
    assert!(tests.contains("menu"), "{requested:?}");
    assert!(!tests.contains("cards_tests"), "{requested:?}");
}
