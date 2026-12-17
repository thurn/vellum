//! Scoped `[product.clippy]` builds and `[family.clippy]` runs: editing a leaf package
//! builds and runs only the edited package and its dependents in both `Checks::gate` and
//! `replay` rechecks, leaving independent packages cached while still failing the gate on
//! warnings in the edited package.

use ignite_core::protocol::hub::RunStage;

use super::*;
use crate::land::both_sides::Sides;
use crate::land::env::{ChecksGate, GateTree, LandGate};

const CLIPPY_MANIFEST: &str = r#"
[product.clippy]
build = "clippy build {packages}"
inputs = ["crate-closure", "rust/Cargo.toml", "rust/Cargo.lock"]
outputs = ["rust/target"]

[family.clippy]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
builds = true
needs = ["clippy"]
list_needs = []
list = "lister clippy"
run = "runner {checks}"
inputs = ["crate-closure", "rust/Cargo.toml", "rust/Cargo.lock"]
"#;

const TRACKED: &[&str] = &[
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    "rust/leaf/Cargo.toml",
    "rust/leaf/src/lib.rs",
    "rust/dep/Cargo.toml",
    "rust/dep/src/lib.rs",
    "rust/other/Cargo.toml",
    "rust/other/src/lib.rs",
];

fn write_workspace(world: &World, leaf_src: &str, leaf_version: char) {
    let files = [
        ("rust/Cargo.toml", "[workspace]\n"),
        ("rust/Cargo.lock", "version = 4\n"),
        ("rust/leaf/Cargo.toml", "[package]\nname = \"leaf\"\n"),
        ("rust/leaf/src/lib.rs", leaf_src),
        ("rust/dep/Cargo.toml", "[package]\nname = \"dep\"\n"),
        ("rust/dep/src/lib.rs", "pub fn dep() {}\n"),
        ("rust/other/Cargo.toml", "[package]\nname = \"other\"\n"),
        ("rust/other/src/lib.rs", "pub fn other() {}\n"),
    ];
    for (path, text) in files {
        let file = world.dir.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
        let c = if path == "rust/leaf/src/lib.rs" {
            leaf_version
        } else {
            'a'
        };
        world
            .git
            .set_object(path, Oid::new(c.to_string().repeat(40)).unwrap());
    }
    for (dir, c) in [
        ("rust", leaf_version),
        ("rust/leaf", leaf_version),
        ("rust/dep", 'a'),
        ("rust/other", 'a'),
    ] {
        world
            .git
            .set_object(dir, Oid::new(c.to_string().repeat(40)).unwrap());
    }
}

fn trees(world: &World, changed: &[&str]) -> FakeTrees {
    let package = |name: &str, deps: &[&str]| ignite_core::inputs::Package {
        name: name.to_owned(),
        dir: format!("rust/{name}"),
        dep_dirs: deps.iter().map(|d| format!("rust/{d}")).collect(),
        runtime_dep_dirs: deps.iter().map(|d| format!("rust/{d}")).collect(),
        workspace: "rust".to_owned(),
        root: "rust".to_owned(),
    };
    let mut trees = FakeTrees::new(&world.dir, changed);
    trees.tracked = TRACKED.iter().map(|s| (*s).to_owned()).collect();
    trees.graph = CrateGraph {
        packages: vec![
            package("leaf", &[]),
            package("dep", &["leaf"]),
            package("other", &[]),
        ],
    };
    trees
}

fn clippy_world() -> World {
    let world = world(CLIPPY_MANIFEST, &[], FakeHistory::default());
    write_workspace(&world, "pub fn leaf() -> i32 { 1 }\n", 'a');
    *world.launcher.listing.lock().unwrap() = "\
        {\"check\": \"clippy:leaf\", \"package\": \"leaf\"}\n\
        {\"check\": \"clippy:dep\", \"package\": \"dep\"}\n\
        {\"check\": \"clippy:other\", \"package\": \"other\"}\n"
        .to_owned();
    world
}

fn memory() -> rusqlite::Connection {
    ignite_store::local::open_in_memory().unwrap()
}

fn gate_options(verb: &str) -> RunOptions {
    RunOptions {
        verb: verb.to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    }
}

fn clippy_builds(requests: &[(TreeId, String, Vec<String>)]) -> Vec<Vec<String>> {
    requests
        .iter()
        .filter(|(_, product, _)| product == "clippy")
        .map(|(_, _, packages)| packages.clone())
        .collect()
}

fn ran_checks(commands: &[Vec<String>]) -> Vec<String> {
    let mut checks: Vec<String> = commands
        .iter()
        .flat_map(|args| args[1..].iter().cloned())
        .collect();
    checks.sort();
    checks
}

#[test]
fn editing_a_leaf_package_scopes_clippy_builds_and_replay_rechecks() {
    let world = clippy_world();
    let tree = TreeId::new("tree-01").unwrap();

    // Prime the verdict cache on the base commit.
    let base = daemon(&world, memory(), trees(&world, &[]));
    let primed = base.gate(&world.ctx, &tree, &gate_options("land"));
    assert!(primed.run.passed(), "{primed:?}");
    assert_eq!(primed.run.outcomes.len(), 3);

    // Edit `leaf` and verify `Checks::gate` builds and runs only `dep` and `leaf`.
    write_workspace(&world, "pub fn leaf() -> i32 { 2 }\n", 'b');
    let edited = daemon(&world, memory(), trees(&world, &["rust/leaf/src/lib.rs"]));
    let builds_before = world.builds.requests().len();
    let runners_before = world.launcher.commands("runner").len();

    let gated = edited.gate(&world.ctx, &tree, &gate_options("land"));
    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(gated.run.outcomes.len(), 3);
    assert_eq!(gated.run.from_cache, 1, "clippy:other stays cached");
    assert_eq!(
        clippy_builds(&world.builds.requests()[builds_before..]),
        vec![vec!["dep".to_owned(), "leaf".to_owned()]]
    );
    assert_eq!(
        ran_checks(&world.launcher.commands("runner")[runners_before..]),
        ["clippy:dep", "clippy:leaf"]
    );

    // Edit `leaf` again and verify a `replay` recheck also builds and runs only `dep` and `leaf`.
    write_workspace(&world, "pub fn leaf() -> i32 { 3 }\n", 'c');
    let replayed = daemon(&world, memory(), trees(&world, &["rust/leaf/src/lib.rs"]));
    let builds_before = world.builds.requests().len();
    let runners_before = world.launcher.commands("runner").len();
    let gate = ChecksGate { checks: replayed };
    let gate_tree = GateTree {
        tree,
        path: world.dir.clone(),
    };

    let verdicts = gate.run_checks_and_families(
        &world.ctx,
        &gate_tree,
        &[],
        &["clippy".to_owned()],
        None,
        &gate_options("replay"),
    );
    assert_eq!(verdicts.len(), 3, "{verdicts:?}");
    assert!(
        verdicts.iter().all(|v| v.outcome == Outcome::Pass),
        "{verdicts:?}"
    );
    assert_eq!(
        clippy_builds(&world.builds.requests()[builds_before..]),
        vec![vec!["dep".to_owned(), "leaf".to_owned()]]
    );
    assert_eq!(
        ran_checks(&world.launcher.commands("runner")[runners_before..]),
        ["clippy:dep", "clippy:leaf"]
    );
}

#[test]
fn a_warning_in_the_edited_leaf_package_fails_the_scoped_gate() {
    let world = clippy_world();
    let tree = TreeId::new("tree-01").unwrap();

    let base = daemon(&world, memory(), trees(&world, &[]));
    let primed = base.gate(&world.ctx, &tree, &gate_options("land"));
    assert!(primed.run.passed(), "{primed:?}");

    write_workspace(&world, "pub fn leaf() -> i32 { 2 }\n", 'b');
    world
        .launcher
        .script("clippy:leaf", &[Some("fail"), Some("fail"), Some("fail")]);
    let edited = daemon(&world, memory(), trees(&world, &["rust/leaf/src/lib.rs"]));
    let gated = edited.gate(&world.ctx, &tree, &gate_options("land"));

    assert!(!gated.run.passed(), "{gated:?}");
    assert_eq!(outcome(&gated.run, "clippy:leaf"), Outcome::Fail);
    assert_eq!(outcome(&gated.run, "clippy:dep"), Outcome::Pass);
    assert_eq!(outcome(&gated.run, "clippy:other"), Outcome::Pass);
    assert_eq!(gated.run.from_cache, 1, "clippy:other stays cached");
}

#[test]
fn a_replay_recheck_runs_only_the_packages_both_sides_touch() {
    let world = clippy_world();
    let tree = TreeId::new("tree-01").unwrap();
    let base = daemon(&world, memory(), trees(&world, &[]));
    assert!(
        base.gate(&world.ctx, &tree, &gate_options("land"))
            .run
            .passed()
    );

    // The change edits `leaf`. `dep` depends on it; `other` does not.
    write_workspace(&world, "pub fn leaf() -> i32 { 2 }\n", 'b');
    let replayed = daemon(&world, memory(), trees(&world, &["rust/leaf/src/lib.rs"]));
    let gate = ChecksGate { checks: replayed };
    let gate_tree = GateTree {
        tree,
        path: world.dir.clone(),
    };
    let recheck = |landed: &str| {
        let sides = Sides {
            change: vec!["rust/leaf/src/lib.rs".to_owned()],
            landed: vec![landed.to_owned()],
        };
        let builds_before = world.builds.requests().len();
        let runners_before = world.launcher.commands("runner").len();
        let verdicts = gate.run_checks_and_families(
            &world.ctx,
            &gate_tree,
            &[],
            &["clippy".to_owned()],
            Some(&sides),
            &gate_options("replay"),
        );
        let ran: Vec<String> = verdicts.iter().map(|v| v.check.to_string()).collect();
        (
            ran,
            clippy_builds(&world.builds.requests()[builds_before..]),
            ran_checks(&world.launcher.commands("runner")[runners_before..]),
        )
    };

    // Commits since that edit only `other` leave every check with a known result.
    let (ran, builds, runners) = recheck("rust/other/src/lib.rs");
    assert!(ran.is_empty(), "{ran:?}");
    assert!(builds.is_empty(), "{builds:?}");
    assert!(runners.is_empty(), "{runners:?}");

    // A commit since that edits `dep`, as a new caller of the changed function would, builds
    // and runs `dep` alone.
    let (ran, builds, runners) = recheck("rust/dep/src/lib.rs");
    assert_eq!(ran, ["clippy:dep"]);
    assert_eq!(builds, [vec!["dep".to_owned()]]);
    assert_eq!(runners, ["clippy:dep"]);
}
