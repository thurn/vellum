//! Scoped `[product.clippy]` builds and `[family.clippy]` runs: editing a leaf package
//! builds and runs only the edited package and its dependents in both `Checks::gate` and
//! `replay` rechecks, leaving independent packages cached while still failing the gate on
//! warnings in the edited package.

use ignite_core::protocol::hub::RunStage;

use super::*;
use crate::checks::Carried;
use crate::land::both_sides::Sides;
use crate::land::env::{ChecksGate, GateTree, LandGate};

const CLIPPY_MANIFEST: &str = r#"
[product.metadata]
build = "metadata build"
inputs = ["rust/Cargo.toml"]
outputs = ["metadata/target"]

[product.clippy]
build = "clippy build {packages}"
inputs = ["crate-closure", "rust/Cargo.toml", "rust/Cargo.lock", "data/embedded.txt"]
outputs = ["rust/target"]

[family.clippy]
kind = "regression"
adapter = "jsonl"
platforms = "any"
always = true
builds = true
needs = ["metadata", "clippy"]
list_needs = ["metadata"]
list = "lister clippy"
run = "runner {checks}"
inputs = ["crate-closure", "rust/Cargo.toml", "rust/Cargo.lock", "data/embedded.txt"]
"#;

const TRACKED: &[&str] = &[
    "checks/test.toml",
    "checks/unrelated.toml",
    "data/embedded.txt",
    "data/runtime.txt",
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
        ("data/embedded.txt", "compiled into every package\n"),
        ("data/runtime.txt", "loaded only at runtime\n"),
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
        target_dirs: Vec::new(),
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
        ..CrateGraph::default()
    };
    trees
}

fn clippy_world() -> World {
    lint_world(CLIPPY_MANIFEST)
}

fn lint_world(manifest: &str) -> World {
    let world = world(manifest, &[], FakeHistory::default());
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
    // Every package reads the workspace manifest, so all three checks run.
    let base = daemon(&world, memory(), trees(&world, &["rust/Cargo.toml"]));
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
    assert_eq!(gated.run.outcomes.len(), 2);
    assert_eq!(
        gated.run.unaffected,
        [name("clippy:other")].into(),
        "the change touches nothing it reads"
    );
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

/// A change to a file no package reads, on a tree with no kept listing and no cached results,
/// built `clippy` for the whole workspace, because the family is in the always set.
#[test]
fn an_always_set_build_family_builds_only_what_the_change_affects() {
    let gate_of = |changed: &str| {
        let world = clippy_world();
        let gated = daemon(&world, memory(), trees(&world, &[changed])).gate(
            &world.ctx,
            &TreeId::new("tree-01").unwrap(),
            &gate_options("land"),
        );
        assert!(gated.run.passed(), "{gated:?}");
        let builds = clippy_builds(&world.builds.requests());
        (
            gated,
            builds,
            ran_checks(&world.launcher.commands("runner")),
        )
    };

    let (gated, builds, ran) = gate_of("data/runtime.txt");
    assert!(builds.is_empty(), "{builds:?}");
    assert!(ran.is_empty(), "{ran:?}");
    assert_eq!(gated.run.unaffected.len(), 3);
    assert!(gated.scoped.is_empty(), "a replay rechecks no clippy");

    let (gated, builds, ran) = gate_of("rust/other/src/lib.rs");
    assert_eq!(builds, [vec!["other".to_owned()]]);
    assert_eq!(ran, ["clippy:other"]);
    assert_eq!(gated.scoped, ["clippy"]);
}

#[test]
fn a_warning_in_the_edited_leaf_package_fails_the_scoped_gate() {
    let world = clippy_world();
    let tree = TreeId::new("tree-01").unwrap();

    // Every package reads the workspace manifest, so all three checks run.
    let base = daemon(&world, memory(), trees(&world, &["rust/Cargo.toml"]));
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
    assert_eq!(gated.run.unaffected, [name("clippy:other")].into());
}

#[test]
fn a_replay_recheck_runs_only_the_packages_both_sides_touch() {
    let recheck = |landed: &str, named: &[CheckName]| {
        // Each replay starts with no listing or verdicts, locally or at the hub.
        let world = clippy_world();
        let leaf = "rust/leaf/src/lib.rs";
        write_workspace(&world, "pub fn leaf() -> i32 { 2 }\n", 'b');
        let gate = ChecksGate {
            checks: daemon(&world, memory(), trees(&world, &[leaf])),
        };
        let gate_tree = GateTree {
            tree: TreeId::new("tree-01").unwrap(),
            path: world.dir.clone(),
        };
        let sides = Sides {
            change: vec![leaf.to_owned()],
            landed: vec![landed.to_owned()],
            ..Sides::default()
        };
        let verdicts = gate.run_checks_and_families(
            &world.ctx,
            &gate_tree,
            named,
            &["clippy".to_owned()],
            Some(&sides),
            &gate_options("replay"),
        );
        assert!(
            verdicts.iter().all(|v| v.outcome == Outcome::Pass),
            "{verdicts:?}"
        );
        let requests = world.builds.requests();
        assert_eq!(world.launcher.commands("lister").len(), 1);
        assert_eq!(
            requests.first().map(|(_, product, _)| product.as_str()),
            Some("metadata")
        );
        let mut ran: Vec<String> = verdicts.iter().map(|v| v.check.to_string()).collect();
        ran.sort_unstable();
        (
            ran,
            clippy_builds(&requests),
            ran_checks(&world.launcher.commands("runner")),
        )
    };

    // A manifest that declares neither the family nor a product it needs holds none of its
    // commands.
    for landed in [
        "data/runtime.txt",
        "rust/other/src/lib.rs",
        "checks/unrelated.toml",
    ] {
        let (ran, builds, runners) = recheck(landed, &[]);
        assert!(ran.is_empty(), "{landed}: {ran:?}");
        assert!(builds.is_empty(), "{landed}: {builds:?}");
        assert!(runners.is_empty(), "{landed}: {runners:?}");
    }

    // The landing edits a caller of the changed function, so only that caller is rechecked.
    let (ran, builds, runners) = recheck("rust/dep/src/lib.rs", &[]);
    assert_eq!(ran, ["clippy:dep"]);
    assert_eq!(builds, [vec!["dep".to_owned()]]);
    assert_eq!(runners, ["clippy:dep"]);

    // Both the changed package and its dependent compile the shared data, and run the commands
    // of the manifest that declares the family.
    for landed in ["data/embedded.txt", "checks/test.toml"] {
        let (ran, builds, runners) = recheck(landed, &[]);
        assert_eq!(ran, ["clippy:dep", "clippy:leaf"], "{landed}");
        assert_eq!(builds, [vec!["dep".to_owned(), "leaf".to_owned()]]);
        assert_eq!(runners, ["clippy:dep", "clippy:leaf"]);
    }

    // An explicitly named check still runs when the landing touches none of its inputs.
    let (ran, builds, runners) = recheck("data/runtime.txt", &[name("clippy:other")]);
    assert_eq!(ran, ["clippy:other"]);
    assert_eq!(builds, [vec!["other".to_owned()]]);
    assert_eq!(runners, ["clippy:other"]);
}

/// `recheck_shared_packages` lints on the replay only the package that both sides edit, and not
/// one that depends on it or reads another input that a landed commit changed.
#[test]
fn a_replay_of_shared_packages_runs_only_the_packages_both_sides_edit() {
    let recheck = |change: &[&str], landed: &str| {
        let mut world = clippy_world();
        world.ctx.config.land.recheck_shared_packages = vec!["clippy".to_owned()];
        write_workspace(&world, "pub fn leaf() -> i32 { 2 }\n", 'b');
        let gate = ChecksGate {
            checks: daemon(&world, memory(), trees(&world, change)),
        };
        let gate_tree = GateTree {
            tree: TreeId::new("tree-01").unwrap(),
            path: world.dir.clone(),
        };
        let sides = Sides {
            change: change.iter().map(|path| (*path).to_owned()).collect(),
            landed: vec![landed.to_owned()],
            ..Sides::default()
        };
        let verdicts = gate.run_checks_and_families(
            &world.ctx,
            &gate_tree,
            &[],
            &["clippy".to_owned()],
            Some(&sides),
            &gate_options("replay"),
        );
        let ran: Vec<String> = verdicts.iter().map(|v| v.check.to_string()).collect();
        (ran, clippy_builds(&world.builds.requests()))
    };
    let leaf = "rust/leaf/src/lib.rs";

    let (ran, builds) = recheck(&[leaf], leaf);
    assert_eq!(ran, ["clippy:leaf"]);
    assert_eq!(builds, [vec!["leaf".to_owned()]]);

    // An edit outside the packages, which every check reads, widens nothing.
    let (ran, builds) = recheck(&[leaf, "rust/Cargo.toml"], leaf);
    assert_eq!(ran, ["clippy:leaf"]);
    assert_eq!(builds, [vec!["leaf".to_owned()]]);

    for landed in ["rust/dep/src/lib.rs", "data/embedded.txt"] {
        let (ran, builds) = recheck(&[leaf], landed);
        assert!(ran.is_empty(), "{landed}: {ran:?}");
        assert!(builds.is_empty(), "{landed}: {builds:?}");
    }
}

/// A landing that lost the race for the tip gates again on the commits landed since. A check is
/// run again only when those commits and the change both reach it: the others have the result of
/// the pass before, or that of the tip.
#[test]
fn a_later_pass_runs_only_the_checks_that_the_change_and_the_landed_commits_both_reach() {
    let world = clippy_world();
    let tree = TreeId::new("tree-01").unwrap();
    write_workspace(&world, "pub fn leaf() -> i32 { 2 }\n", 'b');
    let checks = daemon(&world, memory(), trees(&world, &["rust/leaf/src/lib.rs"]));
    let first = checks.gate(&world.ctx, &tree, &gate_options("land"));
    assert!(first.run.passed(), "{first:?}");
    assert_eq!(
        ran_checks(&world.launcher.commands("runner")),
        ["clippy:dep", "clippy:leaf"]
    );

    let later_pass = |package: &str, version: char| {
        let moved = format!("rust/{package}/src/lib.rs");
        for path in [moved.as_str(), &format!("rust/{package}"), "rust"] {
            let object = Oid::new(version.to_string().repeat(40)).unwrap();
            world.git.set_object(path, object);
        }
        let text = format!("pub fn {package}() -> char {{ '{version}' }}\n");
        fs::write(world.dir.join(&moved), text).unwrap();
        let builds = world.builds.requests().len();
        let runs = world.launcher.commands("runner").len();
        let carried = Carried {
            families: first.scoped.clone(),
            moved: vec![moved],
            rejudged: Some(vec!["clippy".to_owned()]),
            repatched: None,
        };
        let gated = checks.gate_carrying(
            &world.ctx,
            &tree,
            &gate_options("land"),
            Some(&carried),
            &crate::checks::Excused::new(),
        );
        assert!(gated.run.passed(), "{gated:?}");
        assert!(gated.carried.is_empty(), "{gated:?}");
        (
            clippy_builds(&world.builds.requests()[builds..]),
            ran_checks(&world.launcher.commands("runner")[runs..]),
        )
    };

    // The change does not reach `other`, so nothing is built or run.
    let (builds, ran) = later_pass("other", 'c');
    assert!(builds.is_empty(), "{builds:?}");
    assert!(ran.is_empty(), "{ran:?}");
    // `dep` depends on the changed `leaf`, whose own check the landed commit does not reach.
    let (builds, ran) = later_pass("dep", 'd');
    assert_eq!(builds, [vec!["dep".to_owned()]]);
    assert_eq!(ran, ["clippy:dep"]);
}

/// The change edits `registry`, whose lint build leaves out the `set` crates it lists, and
/// `unit`, whose one target compiles the source of `vocab`, a package it does not depend on.
const REGISTRY_FILES: &[&str] = &[
    "rust/registry/src/lib.rs",
    "rust/registry/Cargo.toml",
    "rust/unit/Cargo.toml",
    "rust/set/src/lib.rs",
    "rust/vocab/src/lib.rs",
    "rust/Cargo.toml",
    "rust/Cargo.lock",
    "data/embedded.txt",
];

/// The metadata of that workspace, as Cargo prints it.
const REGISTRY_METADATA: &str = r#"{
  "packages": [
    {"name": "registry", "manifest_path": "/repo/rust/registry/Cargo.toml", "dependencies": [
      {"name": "vocab", "path": "/repo/rust/vocab"},
      {"name": "set", "path": "/repo/rust/set", "target": "cfg(not(lint))"}
    ]},
    {"name": "set", "manifest_path": "/repo/rust/set/Cargo.toml", "dependencies": [
      {"name": "vocab", "path": "/repo/rust/vocab"}
    ]},
    {"name": "unit", "manifest_path": "/repo/rust/unit/Cargo.toml", "dependencies": [],
     "targets": [{"src_path": "/repo/rust/vocab/src/lib.rs"}]},
    {"name": "vocab", "manifest_path": "/repo/rust/vocab/Cargo.toml", "dependencies": []}
  ],
  "workspace_root": "/repo/rust"
}"#;

/// The packages that each of a landing's passes built, on three tips in a row, when `clippy`
/// is declared with `manifest`. The commits before the first tip edit `vocab`, those before the
/// second a set crate, and those before the third `vocab` again, so that its source and the
/// change together break a lint in `unit`. Also returns the checks that failed at the third.
fn three_passes(manifest: &str) -> ([Vec<String>; 3], Vec<String>) {
    let mut world = world(manifest, &[], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    let edit = |path: &str, version: char| {
        let oid = Oid::new(version.to_string().repeat(40)).unwrap();
        for above in std::path::Path::new(path).ancestors() {
            let above = above.to_string_lossy();
            if !above.is_empty() {
                world.git.set_object(&above, oid.clone());
            }
        }
    };
    for path in REGISTRY_FILES {
        let file = world.dir.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, "").unwrap();
        edit(path, 'a');
    }
    *world.launcher.listing.lock().unwrap() = ["registry", "set", "unit", "vocab"]
        .map(|p| format!(r#"{{"check": "clippy:{p}", "package": "{p}"}}"#))
        .join("\n");
    let change = ["rust/registry/src/lib.rs", "rust/unit/Cargo.toml"];
    let mut trees = FakeTrees::new(&world.dir, &change);
    trees.tracked = REGISTRY_FILES.iter().map(|s| (*s).to_owned()).collect();
    trees.graph = CrateGraph::default();
    trees
        .graph
        .add_workspace(REGISTRY_METADATA, "/repo")
        .unwrap();
    let gate = ChecksGate {
        checks: daemon(&world, memory(), trees),
    };
    let gate_tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let mut sides = Sides {
        change: change.map(str::to_owned).to_vec(),
        landed: Vec::new(),
        ..Sides::default()
    };
    let mut failed = Vec::new();
    let built = [
        ("rust/vocab/src/lib.rs", 'b'),
        ("rust/set/src/lib.rs", 'c'),
        ("rust/vocab/src/lib.rs", 'd'),
    ]
    .map(|(landed, version)| {
        edit(landed, version);
        sides.landed.push(landed.to_owned());
        if version == 'd' {
            world.launcher.script("clippy:unit", &[Some("fail"); 3]);
        }
        let before = world.builds.requests().len();
        let verdicts = gate.run_checks_and_families(
            &world.ctx,
            &gate_tree,
            &[],
            &["clippy".to_owned()],
            Some(&sides),
            &gate_options("replay"),
        );
        assert_eq!(
            verdicts.len(),
            2,
            "every pass answers for both: {verdicts:?}"
        );
        failed = verdicts
            .iter()
            .filter(|v| v.outcome == Outcome::Fail)
            .map(|v| v.check.to_string())
            .collect();
        assert!(version == 'd' || failed.is_empty(), "{verdicts:?}");
        clippy_builds(&world.builds.requests()[before..]).concat()
    });
    (built, failed)
}

/// Every landing of a card moved the tip for landings that had edited the registry over all card
/// packages, and each of their next passes built the registry's lints again, with every card
/// package under it. The lint build now sets a `cfg` that leaves those packages out, and a
/// family that says so (`build_cfg`) keeps the result of the pass before.
#[test]
fn a_pass_builds_no_package_for_a_dependency_its_build_leaves_out() {
    let edited = CLIPPY_MANIFEST
        .replace(
            "always = true\n",
            "always = true\ngate_edited_packages = true\n",
        )
        .replace(
            "build = \"clippy build {packages}\"\n",
            "build = \"clippy build {packages}\"\ndir = \"rust\"\n",
        );
    let leaves_out = edited.replace("builds = true\n", "builds = true\nbuild_cfg = \"lint\"\n");
    let both = ["registry".to_owned(), "unit".to_owned()].to_vec();

    let (built, failed) = three_passes(&edited);
    assert_eq!(
        built,
        [both.clone(), vec!["registry".to_owned()], both.clone()]
    );
    assert_eq!(failed, ["clippy:unit"]);

    let (built, failed) = three_passes(&leaves_out);
    assert_eq!(built, [both.clone(), Vec::new(), both]);
    assert_eq!(
        failed,
        ["clippy:unit"],
        "it compiles the source that landed"
    );
}

/// Use the real build manager so that we count commands, including their package
/// arguments, even when several requests use the same completed build.
fn overlapping_replays(reuse: bool) -> Vec<String> {
    use crate::build::{BuildManager, BuildSettings};

    let manifest = CLIPPY_MANIFEST.replace(
        "[product.clippy]",
        &format!("[product.clippy]\ndir = \"rust\"\nreuse_packages = {reuse}"),
    );
    let mut world = lint_world(&manifest);
    let settings = &world.checks.settings;
    world.ctx.builds = Arc::new(BuildManager::new(
        BuildSettings {
            manifest: settings.manifest.clone().into(),
            checks: world.ctx.config.repository.checks.clone(),
            records: world.dir.join("build-records"),
            cores: 1,
            class: Class::Land,
            ignite: settings.ignite_exe.clone(),
            shims: settings.shims.clone(),
        },
        world.launcher.clone(),
        world.git.clone(),
        Arc::new(trees(&world, &[])),
    ));
    // The scripted Cargo tree reports the same features for every selection.
    *world.launcher.nextest_run.lock().unwrap() = "dep v1|\nleaf v1|\nother v1|\n".to_owned();
    let gate = ChecksGate {
        checks: daemon(&world, memory(), trees(&world, &[])),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    // Ask for fresh diagnostics even when a previous pass would supply a verdict.
    let mut options = gate_options("replay");
    options.rerun = true;
    let replay = |packages: &[&str], warning: bool| {
        // Give the check and its confirmation the same diagnostic on this pass.
        let result = if warning { "fail" } else { "pass" };
        world.launcher.script("clippy:leaf", &[Some(result); 2]);
        let checks: Vec<_> = packages
            .iter()
            .map(|p| name(&format!("clippy:{p}")))
            .collect();
        let verdicts =
            gate.run_checks_and_families(&world.ctx, &tree, &checks, &[], None, &options);
        assert_eq!(verdicts.len(), checks.len(), "{verdicts:?}");
        for check in checks {
            let expected = if warning && check == name("clippy:leaf") {
                Outcome::Fail
            } else {
                Outcome::Pass
            };
            assert!(
                verdicts
                    .iter()
                    .any(|v| v.check == check && v.outcome == expected),
                "{check} expected {expected:?} in {verdicts:?}"
            );
        }
    };
    replay(&["dep", "leaf"], false);
    fs::create_dir_all(world.dir.join("rust/target")).unwrap();
    fs::write(world.dir.join("rust/target/output"), "built").unwrap();

    let edit = |package: &str, version: char| {
        let dir = format!("rust/{package}");
        let source = format!("{dir}/src/lib.rs");
        fs::write(
            world.dir.join(&source),
            format!("pub fn {package}_{version}() {{}}"),
        )
        .unwrap();
        for path in [source.as_str(), &dir, "rust"] {
            world
                .git
                .set_object(path, Oid::new(version.to_string().repeat(40)).unwrap());
        }
    };
    // A change to dep expires the pair's build, but leaves leaf current.
    edit("dep", 'b');
    let all = ["dep", "leaf", "other"];
    replay(&all, true);

    // The dependency and its caller both need to be built again.
    edit("leaf", 'c');
    replay(&all, false);
    world
        .git
        .set_object("data/embedded.txt", Oid::new("d".repeat(40)).unwrap());
    replay(&all, false);

    // Cargo already reported workspace features for all three together.
    // Building dep alone now would enable a different feature on leaf.
    edit("dep", 'e');
    *world.launcher.nextest_run.lock().unwrap() = "dep v1|\nleaf v1|extra\n".to_owned();
    replay(&all, false);
    world
        .launcher
        .commands("clippy")
        .iter()
        .map(|args| args.join(" "))
        .collect()
}

#[test]
fn overlapping_clippy_builds_keep_diagnostics_and_rebuild_changed_inputs() {
    let pair = "clippy build -p dep -p leaf";
    let all = "clippy build -p dep -p leaf -p other";
    assert_eq!(overlapping_replays(false), [pair, all, all, all, all]);
    assert_eq!(
        overlapping_replays(true),
        [pair, "clippy build -p dep -p other", pair, all, all]
    );
}

/// A retried landing runs its `early = true` families before the gate. That pass once listed them
/// with no package scope, so a one-crate edit linted every dependent of the crate too.
#[test]
fn a_retrys_early_pass_builds_the_packages_the_gate_builds() {
    let manifest = CLIPPY_MANIFEST
        .replace(
            "builds = true\n",
            "builds = true\nearly = true\ngate_edited_packages = true\n",
        )
        .replace("[product.clippy]\n", "[product.clippy]\ndir = \"rust\"\n");
    let built = |changed: &str, early_pass: bool| {
        let mut world = lint_world(&manifest);
        world.ctx.config.gate.zero_extra_builds = true;
        write_workspace(&world, "pub fn leaf() -> i32 { 2 }\n", 'b');
        let checks = daemon(&world, memory(), trees(&world, &[changed]));
        let tree = TreeId::new("tree-01").unwrap();
        if early_pass {
            let gate_tree = GateTree {
                tree,
                path: world.dir.clone(),
            };
            let run = ChecksGate { checks }.recheck_early_prepass(
                &world.ctx,
                &gate_tree,
                &gate_options("land"),
                &[],
                &crate::checks::Excused::new(),
            );
            assert!(run.passed(), "{run:?}");
        } else {
            let gated = checks.gate(&world.ctx, &tree, &gate_options("land"));
            assert!(gated.run.passed(), "{gated:?}");
        }
        clippy_builds(&world.builds.requests())
    };

    for (changed, packages) in [
        ("rust/leaf/src/lib.rs", &["leaf"][..]),
        ("rust/Cargo.lock", &["dep", "leaf", "other"][..]),
    ] {
        assert_eq!(built(changed, false), [packages], "the gate, {changed}");
        assert_eq!(built(changed, true), [packages], "the retry, {changed}");
    }
}
