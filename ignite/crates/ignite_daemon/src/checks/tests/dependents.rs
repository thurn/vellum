//! A gate that builds only the packages a change edits (`[gate] zero_extra_builds`) also builds
//! the test packages a family names in `scope_dependents` that depend on them. On 2026-12-16 a
//! change to the main menu's two library packages built and listed those two alone, so every
//! menu test, each in a test package that depends on them, was left cold to the tip, where
//! eight of them failed.

use ignite_core::protocol::hub::RunStage;

use super::*;

/// A Rust test family over a workspace in `rust/`, scoped to the edited packages and the test
/// packages that depend on them.
const MANIFEST: &str = r#"
[product.rust-tests]
build = "cargo build --tests {packages}"
dir = "rust"
inputs = ["crate-closure", "rust/Cargo.toml"]
outputs = ["rust/target"]

[family.rust]
kind = "regression"
adapter = "nextest"
platforms = ["macos"]
needs = ["rust-tests"]
list = "cargo nextest list {packages}"
run = "cargo nextest run {packages}"
inputs = ["crate-closure", "rust/Cargo.toml"]
scope_dependents = ["*_tests"]
# A share of the gate, which the checks it chooses by score are charged to.
cpu_minutes = 1.0
"#;

/// `menu` is the edited library. `menu_tests` depends on it, `inspect_tests` on `inspect`,
/// which depends on it, and `cards_tests` on neither.
const METADATA: &str = r#"{"packages": [
    {"name": "menu", "manifest_path": "/repo/rust/crates/menu/Cargo.toml", "dependencies": []},
    {"name": "inspect", "manifest_path": "/repo/rust/crates/inspect/Cargo.toml",
     "dependencies": [{"name": "menu", "kind": null, "path": "/repo/rust/crates/menu"}]},
    {"name": "menu_tests", "manifest_path": "/repo/rust/crates/menu_tests/Cargo.toml",
     "dependencies": [{"name": "menu", "kind": "dev", "path": "/repo/rust/crates/menu"}]},
    {"name": "inspect_tests", "manifest_path": "/repo/rust/crates/inspect_tests/Cargo.toml",
     "dependencies": [{"name": "inspect", "kind": null, "path": "/repo/rust/crates/inspect"}]},
    {"name": "cards_tests", "manifest_path": "/repo/rust/crates/cards_tests/Cargo.toml",
     "dependencies": []}],
    "workspace_root": "/repo/rust"}"#;

/// A listing with one test in each test package, on one line as nextest prints it.
fn listing() -> String {
    let suites: Vec<String> = [
        ("menu_tests", "the_exit_quits_once"),
        ("inspect_tests", "keyboard_cancels_the_list"),
        ("cards_tests", "exile"),
    ]
    .iter()
    .map(|(package, test)| {
        format!(
            r#""{package}": {{"binary-id": "{package}", "binary-name": "{package}", "package-name": "{package}", "testcases": {{"{test}": {{"ignored": false, "filter-match": {{"status": "matches"}}}}}}}}"#
        )
    })
    .collect();
    format!(r#"{{"rust-suites": {{{}}}}}"#, suites.join(", "))
}

const PACKAGES: &[&str] = &[
    "menu",
    "inspect",
    "menu_tests",
    "inspect_tests",
    "cards_tests",
];

fn gate(manifest: &str) -> (World, GateRun) {
    let mut world = world(manifest, &[], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    // Every check the gate may build for is chosen, so what is left out is left out by scope.
    world.ctx.config.gate.threshold = 0.0;
    for path in ["rust/Cargo.lock", "rust/Cargo.toml", "rust/crates"] {
        world
            .git
            .set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    for package in PACKAGES {
        world.git.set_object(
            &format!("rust/crates/{package}"),
            Oid::new("a".repeat(40)).unwrap(),
        );
    }
    *world.launcher.listing.lock().unwrap() = listing();
    let changed = ["rust/crates/menu/src/lib.rs"];
    let mut trees = FakeTrees::new(&world.dir, &changed);
    trees.tracked = [
        "rust/Cargo.lock",
        "rust/Cargo.toml",
        "rust/crates/menu/src/lib.rs",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    trees.graph.add_workspace(METADATA, "/repo").unwrap();
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        trees,
    );
    let options = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    };
    let gated = checks.gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &options);
    (world, gated)
}

fn built(world: &World) -> Vec<Vec<String>> {
    world
        .builds
        .requests()
        .into_iter()
        .map(|(_, product, packages)| {
            assert_eq!(product, "rust-tests");
            packages
        })
        .collect()
}

fn ran(gated: &GateRun) -> Vec<&str> {
    gated.run.outcomes.iter().map(|(c, _)| c.as_str()).collect()
}

#[test]
fn a_library_change_builds_and_runs_the_test_packages_that_depend_on_it() {
    let (world, gated) = gate(MANIFEST);

    assert!(gated.run.cold_families.is_empty(), "{gated:?}");
    let built = built(&world);
    assert!(!built.is_empty(), "{gated:?}");
    for packages in &built {
        assert_eq!(packages, &["menu", "menu_tests", "inspect_tests"]);
    }
    let ran = ran(&gated);
    assert!(
        ran.contains(&"rust:menu_tests::the_exit_quits_once"),
        "{ran:?}"
    );
    assert!(
        ran.contains(&"rust:inspect_tests::keyboard_cancels_the_list"),
        "{ran:?}"
    );
    assert!(!ran.contains(&"rust:cards_tests::exile"), "{ran:?}");
}

#[test]
fn without_scope_dependents_a_library_change_leaves_its_tests_cold() {
    let manifest = MANIFEST.replace("scope_dependents = [\"*_tests\"]\n", "");
    let (world, gated) = gate(&manifest);

    for packages in built(&world) {
        assert_eq!(packages, ["menu"]);
    }
    assert!(
        !ran(&gated)
            .iter()
            .any(|check| check.starts_with("rust:menu_tests")),
        "{gated:?}"
    );
}
