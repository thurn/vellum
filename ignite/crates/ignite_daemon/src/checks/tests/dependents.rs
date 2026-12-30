//! A gate that builds only the packages a change edits (`[gate] zero_extra_builds`) also builds
//! the test packages a family names in `scope_dependents` that depend on them. On 2026-12-16 a
//! change to the main menu's two library packages built and listed those two alone, so every
//! menu test, each in a test package that depends on them, was left cold to the tip, where
//! eight of them failed.

use std::fmt::Write;

use ignite_core::protocol::hub::RunStage;
use ignite_core::traits::Builds as _;

use super::*;
use crate::land::both_sides::Sides;
use crate::land::env::{ChecksGate, GateTree, LandGate as _};

/// A Rust test family over a workspace in `rust/`, scoped to the edited packages and the test
/// packages that depend on them.
pub(super) const MANIFEST: &str = r#"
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

pub(super) fn workspace(manifest: &str, changed: &[&str]) -> World {
    let mut world = world(manifest, &[], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    // Every check the gate may build for is chosen, so what is left out is left out by scope.
    world.ctx.config.gate.threshold = 0.0;
    for path in [
        "rust/Cargo.lock",
        "rust/Cargo.toml",
        "rust/crates",
        "tools/lint.py",
    ] {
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
    let mut trees = FakeTrees::new(&world.dir, changed);
    trees.tracked = [
        "tools/lint.py",
        "rust/Cargo.lock",
        "rust/Cargo.toml",
        "rust/crates/menu/src/lib.rs",
        ROOM,
        VIEW,
        "rust/crates/menu_tests/tests/room.rs",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    trees.graph.add_workspace(METADATA, "/repo").unwrap();
    world.checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        trees,
    );
    world
}

pub(super) fn land(world: &World) -> GateRun {
    let options = RunOptions {
        verb: "land".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    };
    world
        .checks
        .gate(&world.ctx, &TreeId::new("tree-01").unwrap(), &options)
}

fn gate(manifest: &str) -> (World, GateRun) {
    let world = workspace(manifest, &["rust/crates/menu/src/lib.rs"]);
    let gated = land(&world);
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

#[test]
fn a_change_to_packages_the_filterset_leaves_out_builds_and_lists_nothing() {
    let manifest = MANIFEST.replace(
        "scope_dependents = [\"*_tests\"]\n",
        "listing_excludes = [\"menu\"]\n",
    );
    let (world, gated) = gate(&manifest);

    assert!(gated.run.passed(), "{gated:?}");
    assert!(gated.run.cold_families.is_empty(), "{gated:?}");
    assert!(built(&world).is_empty(), "{gated:?}");
    assert!(world.launcher.commands("cargo").is_empty(), "{gated:?}");
}

#[test]
fn a_scope_holding_any_package_the_filterset_keeps_is_still_listed() {
    let manifest = MANIFEST.replace(
        "scope_dependents",
        "listing_excludes = [\"menu\"]\nscope_dependents",
    );
    let (world, gated) = gate(&manifest);

    assert!(!world.launcher.commands("cargo").is_empty(), "{gated:?}");
    assert!(
        ran(&gated).contains(&"rust:menu_tests::the_exit_quits_once"),
        "{gated:?}"
    );
}

/// [`METADATA`] in which `package` is a library with `test = false`, as `cargo metadata` prints it.
fn untested(package: &str) -> String {
    let name = format!(r#""name": "{package}","#);
    assert!(METADATA.contains(&name));
    let targets = format!(
        r#"{name} "targets": [{{"src_path": "/repo/rust/crates/{package}/src/lib.rs", "test": false}}],"#
    );
    METADATA.replace(&name, &targets)
}

/// The gate of a change to `changed` in a workspace whose `package` has no test target.
fn gate_with_untested(package: &str, changed: &[&str]) -> (World, GateRun) {
    let manifest = MANIFEST.replace("scope_dependents = [\"*_tests\"]\n", "");
    let mut world = workspace(&manifest, changed);
    let mut trees = FakeTrees::new(&world.dir, changed);
    trees.tracked = ["rust/Cargo.lock", "rust/Cargo.toml"]
        .iter()
        .chain(changed)
        .map(|path| (*path).to_owned())
        .collect();
    let metadata = untested(package);
    trees.graph.add_workspace(&metadata, "/repo").unwrap();
    let db = ignite_store::local::open_in_memory().unwrap();
    world.checks = daemon(&world, db, trees);
    let gated = land(&world);
    (world, gated)
}

/// A library whose tests are in another package was built with all it depends on, to list none.
#[test]
fn a_change_to_a_package_without_test_targets_builds_and_lists_nothing() {
    let (world, gated) = gate_with_untested("menu", &["rust/crates/menu/src/lib.rs"]);

    assert!(gated.run.passed(), "{gated:?}");
    assert!(gated.run.cold_families.is_empty(), "{gated:?}");
    assert!(built(&world).is_empty(), "{gated:?}");
    assert!(world.launcher.commands("cargo").is_empty(), "{gated:?}");
}

#[test]
fn a_change_to_two_packages_builds_only_the_one_with_test_targets() {
    let changed = [
        "rust/crates/menu/src/lib.rs",
        "rust/crates/menu_tests/tests/room.rs",
    ];
    let (world, gated) = gate_with_untested("menu", &changed);

    let built = built(&world);
    assert!(!built.is_empty(), "{gated:?}");
    for packages in built {
        assert_eq!(packages, ["menu_tests"]);
    }
    assert!(
        ran(&gated).contains(&"rust:menu_tests::the_exit_quits_once"),
        "{gated:?}"
    );
}

const ROOM: &str = "rust/crates/menu/src/screens/start/room.rs";
const VIEW: &str = "rust/crates/menu/src/screens/start/view/menu/room.rs";
const HOST: &str = "rust:menu_tests::all::screens::room::host";
const GUEST: &str = "rust:menu_tests::all::screens::room::guest";

/// The landing builds the test binaries but leaves the recording pack cold.
/// Even the listing uses up the budget. Only the named tests should run.
fn room_world(changed: &[&str], direct: bool) -> World {
    let mut manifest = MANIFEST
        .replace(
            r#"needs = ["rust-tests"]"#,
            r#"needs = ["rust-tests", "recordings"]
list_needs = ["rust-tests"]"#,
        )
        .replace(
            "run = \"cargo nextest",
            "run = \"cargo prepare pack cargo nextest",
        );
    if direct {
        write!(
            manifest,
            r#"
gate_inputs_direct_nextest = true
gate_inputs = {{ "rust:menu_tests::all::screens::room::" = ["{ROOM}", "{VIEW}"] }}
"#
        )
        .unwrap();
    }
    manifest.push_str(
        r#"
[product.recordings]
build = "make recordings"
inputs = ["rust/Cargo.toml"]
outputs = ["recordings"]
"#,
    );
    let mut world = workspace(&manifest, changed);
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.gate.total_cpu_minutes = 0;
    assert!(world.ctx.config.family_shares());
    let mut tests = serde_json::Map::new();
    let mut results = String::new();
    for test in [
        "screens::room::host",
        "screens::room::guest",
        "screens::replay",
    ] {
        tests.insert(
            test.to_owned(),
            serde_json::json!({
                "ignored": false, "filter-match": {"status": "matches"}
            }),
        );
        writeln!(
            results,
            "{{\"type\":\"test\",\"event\":\"ok\",\"name\":\"menu_tests::all${test}\"}}"
        )
        .unwrap();
    }
    *world.launcher.listing.lock().unwrap() = serde_json::json!({
        "rust-suites": {"menu_tests::all": {
            "binary-id": "menu_tests::all", "binary-name": "all",
            "package-name": "menu_tests", "testcases": tests
        }}
    })
    .to_string();
    *world.launcher.nextest_run.lock().unwrap() = results;
    world
}

#[test]
fn a_room_edit_runs_host_and_guest_from_the_listed_packages_even_after_a_cached_pass() {
    let changed = [ROOM, VIEW, "rust/crates/menu/src/lib.rs"];
    let before = room_world(&changed, false);
    let old = land(&before);
    assert!(old.run.passed() && ran(&old).is_empty(), "{old:?}");
    let world = room_world(&changed, true);
    let base = land(&world);
    assert!(base.run.passed(), "{base:?}");
    assert_eq!(ran(&base), [GUEST, HOST], "{base:?}");
    // Running the tests asks for a subset of the listing build a second time.
    // The build manager reports it current, so compare builds and package sets.
    assert_eq!(base.run.builds, old.run.builds);
    let packages = |w: &World| {
        built(w)
            .into_iter()
            .flatten()
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(packages(&world), packages(&before));
    assert_eq!(land(&world).run.from_cache, 2);

    world
        .git
        .set_object("rust/crates/menu", Oid::new("c".repeat(40)).unwrap());
    let edited = land(&world);
    assert_eq!(edited.run.ran, 2, "{edited:?}");
    assert!(edited.run.passed(), "{edited:?}");

    // A different landing changed the tests before the final merge. The room
    // paths still select both checks, but neither old result covers the new code.
    world
        .git
        .set_object("rust/crates/menu_tests", Oid::new("b".repeat(40)).unwrap());
    let merged = land(&world);
    assert!(merged.run.passed(), "{merged:?}");
    assert_eq!(merged.run.ran, 2, "{merged:?}");
    assert_eq!(ran(&merged), [GUEST, HOST]);
    assert!(
        built(&world)
            .iter()
            .all(|packages| packages.iter().all(|p| p != "cards_tests"))
    );
    let commands = world.launcher.commands("cargo");
    assert!(commands.iter().all(|args| args[1] == "nextest"));
}

#[test]
fn a_fresh_unrelated_edit_keeps_the_same_builds_and_skips_the_room() {
    let changed = ["rust/crates/menu/src/lib.rs"];
    let before = room_world(&changed, false);
    let after = room_world(&changed, true);
    for world in [&before, &after] {
        let gated = land(world);
        assert!(gated.run.passed(), "{gated:?}");
        assert!(ran(&gated).is_empty(), "{gated:?}");
    }
    assert!(!built(&before).is_empty());
    assert_eq!(built(&after), built(&before));
}

#[test]
fn verification_still_runs_the_room_and_replay_with_the_recording_pack() {
    let world = room_world(&[ROOM], true);
    let run = world.checks.run(
        &world.ctx,
        &TreeId::new("tree-01").unwrap(),
        &[
            name(HOST),
            name(GUEST),
            name("rust:menu_tests::all::screens::replay"),
        ],
        &RunOptions {
            class: Class::Tip,
            stage: RunStage::TipBefore,
            ..options(false)
        },
    );
    assert!(run.passed(), "{run:?}");
    assert_eq!(run.ran, 3);
    assert!(
        world
            .builds
            .requests()
            .iter()
            .any(|(_, p, _)| p == "recordings")
    );
    assert!(
        world
            .launcher
            .commands("cargo")
            .iter()
            .any(|args| args[1] == "prepare")
    );
}

/// The shape of the engine's layout test: a `gate_inputs_direct_nextest` test in the library
/// the change edits. The tree has no build of that product at the changed inputs, and the gate
/// has no CPU minutes at all. It still builds the edited package and runs the test. What it
/// reports as `deferred products` is for another package's test, which needs a wider build.
#[test]
fn a_direct_gate_test_without_a_current_product_is_built_and_run() {
    const CONTRACT: &str = "rust:menu::layout_contract";
    let manifest = MANIFEST.replace(
        r#"needs = ["rust-tests"]"#,
        r#"needs = ["rust-tests"]
list_needs = ["rust-tests"]
gate_inputs_direct_nextest = true
gate_inputs = { "rust:menu::layout_contract" = ["rust/crates/menu/src/**/*.rs"] }"#,
    );
    let mut world = workspace(&manifest, &["rust/crates/menu/src/lib.rs"]);
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.family_shares = true;
    world.ctx.config.gate.total_cpu_minutes = 0;
    let suites: serde_json::Map<_, _> = [("menu", "layout_contract"), ("cards_tests", "exile")]
        .into_iter()
        .map(|(package, test)| {
            let cases = serde_json::Map::from_iter([(
                test.to_owned(),
                serde_json::json!({"ignored": false, "filter-match": {"status": "matches"}}),
            )]);
            let suite = serde_json::json!({
                "binary-id": package, "binary-name": package, "package-name": package,
                "testcases": cases
            });
            (package.to_owned(), suite)
        })
        .collect();
    *world.launcher.listing.lock().unwrap() =
        serde_json::json!({ "rust-suites": suites }).to_string();
    *world.launcher.nextest_run.lock().unwrap() =
        "{\"type\":\"test\",\"event\":\"ok\",\"name\":\"menu::menu$layout_contract\"}\n".to_owned();
    let tree = TreeId::new("tree-01").unwrap();
    let edited = vec!["menu".to_owned()];
    assert!(!world.builds.current(&tree, "rust-tests", &edited));

    let gated = land(&world);

    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(ran(&gated), [CONTRACT], "{gated:?}");
    let builds = built(&world);
    assert!(!builds.is_empty(), "{gated:?}");
    for packages in &builds {
        assert!(packages.contains(&edited[0]), "{builds:?}");
        assert!(!packages.contains(&"cards_tests".to_owned()), "{builds:?}");
    }
    assert!(
        gated
            .price_lines
            .contains(&("deferred".to_owned(), "products rust-tests".to_owned())),
        "{:?}",
        gated.price_lines
    );
}

const LINT_MANIFEST: &str = r#"
[product.python-env]
build = "true"
inputs = []
outputs = ["tools/.venv"]

[product.lint]
compiles = true
build = "cargo check {packages}"
dir = "rust"
inputs = ["crate-closure", "rust/Cargo.toml"]
outputs = ["rust/target/lint"]

[family.lint]
kind = "regression"
adapter = "jsonl"
platforms = ["macos"]
needs = ["python-env", "lint"]
list_needs = ["python-env"]
always = true
gate_edited_packages = true
builds = true
early = true
list = "lister"
run = "runner {checks}"
inputs = ["tools/lint.py"]
cpu_minutes = 1.0
"#;

fn lint_workspace(changed: &[&str], regressions: &[(&str, &str)]) -> World {
    lint_workspace_of(METADATA, changed, regressions)
}

/// [`lint_workspace`] over the packages that `metadata` describes.
fn lint_workspace_of(metadata: &str, changed: &[&str], regressions: &[(&str, &str)]) -> World {
    let mut world = world(LINT_MANIFEST, &[], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.threshold = 0.0;
    if !regressions.is_empty() {
        world.hub.set_open_regressions(
            regressions
                .iter()
                .map(
                    |&(check, ticket)| ignite_core::protocol::hub::OpenRegression {
                        check: CheckName::new(check).unwrap(),
                        ticket: ticket.parse().unwrap(),
                        off: false,
                        retiring: false,
                    },
                )
                .collect(),
        );
    }
    for path in [
        "rust/Cargo.lock",
        "rust/Cargo.toml",
        "rust/crates",
        "rust/crates/menu/src",
        "tools/lint.py",
    ] {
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
    let listing: String = PACKAGES
        .iter()
        .map(|p| format!(r#"{{"check":"lint:{p}","inputs":["crate:{p}"],"package":"{p}"}}"#))
        .collect::<Vec<_>>()
        .join("\n");
    *world.launcher.listing.lock().unwrap() = listing;
    let mut trees = FakeTrees::new(&world.dir, changed);
    trees.tracked = [
        "tools/lint.py",
        "rust/Cargo.lock",
        "rust/Cargo.toml",
        "rust/crates/menu/src/lib.rs",
        "rust/crates/inspect/src/lib.rs",
        "rust/crates/menu_tests/tests/room.rs",
        "rust/crates/cards_tests/src/lib.rs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    trees.graph.add_workspace(metadata, "/repo").unwrap();
    world.checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        trees,
    );
    world
}

fn lint_built(world: &World) -> Vec<Vec<String>> {
    world
        .builds
        .requests()
        .into_iter()
        .filter(|(_, product, _)| product == "lint")
        .map(|(_, _, packages)| packages)
        .collect()
}

/// An `always = true` JSONL lint family with `gate_edited_packages = true` builds and checks
/// only the directly edited package in the landing gate, leaving unedited downstream packages
/// to tip and train verification.
#[test]
fn gate_edited_packages_scopes_always_jsonl_family_to_edited_package() {
    let world = lint_workspace(&["rust/crates/menu/src/lib.rs"], &[]);
    let gated = land(&world);

    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(ran(&gated), ["lint:menu"], "{gated:?}");
    assert_eq!(lint_built(&world), vec![vec!["menu".to_owned()]]);
    assert!(
        gated.left >= 2,
        "downstream packages should be left to tip: {gated:?}"
    );
}

/// Editing a non-crate input of the family or product (such as the workspace manifest) falls
/// back to building and linting every affected package.
#[test]
fn gate_edited_packages_builds_whole_when_non_crate_input_changes() {
    let world = lint_workspace(&["rust/crates/menu/src/lib.rs", "rust/Cargo.toml"], &[]);
    let gated = land(&world);

    assert!(gated.run.passed(), "{gated:?}");
    let checked = ran(&gated);
    assert!(checked.contains(&"lint:menu"), "{checked:?}");
    assert!(checked.contains(&"lint:inspect"), "{checked:?}");
    assert!(checked.contains(&"lint:cards_tests"), "{checked:?}");
}

/// Repairing a regression of the family builds the whole product so the regressed downstream
/// package is verified in the landing gate.
#[test]
fn gate_edited_packages_builds_whole_when_repairing_regression() {
    let world = lint_workspace(
        &["rust/crates/menu/src/lib.rs"],
        &[("lint:inspect", "tk.7")],
    );
    let gated = land(&world);

    assert!(gated.run.passed(), "{gated:?}");
    let checked = ran(&gated);
    assert!(checked.contains(&"lint:menu"), "{checked:?}");
    assert!(checked.contains(&"lint:inspect"), "{checked:?}");
}

/// The packages that the replay of a change to `change` lints and builds when `landed` holds the
/// paths of the commits landed since its gated base.
fn lint_replayed(change: &[&str], landed: &[&str], named: &[&str]) -> Vec<String> {
    lint_replayed_in(METADATA, change, landed, named)
}

/// [`lint_replayed`] over the packages that `metadata` describes.
fn lint_replayed_in(
    metadata: &str,
    change: &[&str],
    landed: &[&str],
    named: &[&str],
) -> Vec<String> {
    let world = lint_workspace_of(metadata, change, &[]);
    let gate = ChecksGate {
        checks: world.checks.clone(),
    };
    let tree = GateTree {
        tree: TreeId::new("tree-01").unwrap(),
        path: world.dir.clone(),
    };
    let owned = |paths: &[&str]| paths.iter().map(|p| (*p).to_owned()).collect();
    let sides = Sides {
        change: owned(change),
        landed: owned(landed),
        ..Sides::default()
    };
    let named: Vec<_> = named.iter().map(|n| CheckName::new(*n).unwrap()).collect();
    let options = RunOptions {
        verb: "replay".to_owned(),
        class: Class::Land,
        stage: RunStage::Gate,
        rerun: false,
        ticket: Some("tk.7".parse().unwrap()),
        session: None,
        reserve: None,
    };
    let families = ["lint".to_owned()];
    let verdicts =
        gate.run_checks_and_families(&world.ctx, &tree, &named, &families, Some(&sides), &options);
    assert!(
        verdicts.iter().all(|v| v.outcome == Outcome::Pass),
        "{verdicts:?}"
    );
    let mut linted: Vec<String> = verdicts
        .iter()
        .filter_map(|v| v.check.as_str().strip_prefix("lint:").map(str::to_owned))
        .collect();
    linted.sort();
    let mut built: Vec<String> = lint_built(&world).concat();
    built.sort();
    assert_eq!(built, linted, "a replay builds what it lints");
    linted
}

const MENU: &str = "rust/crates/menu/src/lib.rs";
const INSPECT: &str = "rust/crates/inspect/src/lib.rs";

/// The gate of a change to a library leaves the packages that depend on it to the tip, and its
/// replay over another change to the library used to build and lint every one of them.
#[test]
fn a_replay_leaves_packages_neither_side_edits_to_the_tip() {
    assert_eq!(lint_replayed(&[MENU], &[MENU], &[]), ["menu"]);
}

/// A replay lints a downstream package edited by the change when a landed commit touches its
/// dependency, and leaves downstream packages edited only by landed commits to tip and train
/// verification, matching the gate.
#[test]
fn a_replay_lints_only_the_changes_edited_packages() {
    assert_eq!(
        lint_replayed(&[MENU], &[INSPECT], &[]),
        Vec::<String>::new()
    );
    assert_eq!(lint_replayed(&[INSPECT], &[MENU], &[]), ["inspect"]);
}

/// A replay keeps the checks it is asked for by name, and every check when the change edits an
/// input outside the packages. Such an edit in a landed commit passed that commit's own gate.
#[test]
fn a_replay_keeps_named_checks_and_the_whole_family_for_a_workspace_input() {
    assert_eq!(
        lint_replayed(&[MENU], &[MENU], &["lint:inspect"]),
        ["inspect", "menu"]
    );
    let manifest = "rust/Cargo.toml";
    let every = lint_replayed(&[MENU, manifest], &[MENU], &[]);
    assert!(every.contains(&"inspect".to_owned()), "{every:?}");
    assert_eq!(lint_replayed(&[MENU], &[MENU, manifest], &[]), ["menu"]);
}

/// [`METADATA`] in which `cards_tests` compiles the library of `menu` with its unit tests, through
/// the path of one of its targets. It does not depend on `menu`.
fn compiles_menu() -> String {
    let name = r#""name": "cards_tests","#;
    assert!(METADATA.contains(name));
    let source = "/repo/rust/crates/cards_tests/../menu/src/lib.rs";
    let targets = format!(r#"{name} "targets": [{{"src_path": "{source}", "test": true}}],"#);
    METADATA.replace(name, &targets)
}

/// A lint in a library's unit tests is reported for the package whose target compiles them. The
/// gate linted only the package that holds the edited file, so the warning failed at the tip.
#[test]
fn a_gate_lints_every_package_that_compiles_the_edited_file() {
    let world = lint_workspace_of(&compiles_menu(), &[ROOM], &[]);
    let gated = land(&world);

    assert!(gated.run.passed(), "{gated:?}");
    assert_eq!(ran(&gated), ["lint:menu", "lint:cards_tests"], "{gated:?}");
    assert_eq!(lint_built(&world), [["cards_tests", "menu"]]);

    // A file of `menu` outside the directory of the target's root file is not compiled there.
    let world = lint_workspace_of(&compiles_menu(), &["rust/crates/menu/build.rs"], &[]);
    let gated = land(&world);
    assert_eq!(ran(&gated), ["lint:menu"], "{gated:?}");
}

/// The replay of that change lints the same packages as its gate, and neither lints a package
/// that does not compile the file, although a landed commit edits it.
#[test]
fn a_replay_lints_every_package_that_compiles_the_edited_file() {
    let metadata = compiles_menu();
    assert_eq!(
        lint_replayed_in(&metadata, &[ROOM], &[MENU, INSPECT], &[]),
        ["cards_tests", "menu"]
    );
    assert_eq!(
        lint_replayed_in(&metadata, &[INSPECT], &[MENU, INSPECT], &[]),
        ["inspect"]
    );
}

mod module_gate;
