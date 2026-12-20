//! Disjoint compatible package requests known at preparation combine into one Cargo test build,
//! while incompatible requests stay separate and failed work cannot publish a passing state.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

use ignite_core::protocol::Class;
use ignite_core::traits::{Builds, CommandSpec, Launcher, Reserve, RunResult};

use super::*;
use crate::build::{BuildManager, BuildSettings};

const CARDS_V1: &str = "//! The cards.\npub fn exile() {}\n";
const CARDS_CODE: &str = "//! The cards.\npub fn exile() { let _ = 1; }\n";

pub(super) struct DisjointLauncher {
    dir: PathBuf,
    next: AtomicU64,
    pub(super) builds: Mutex<Vec<Vec<String>>>,
    pub(super) fail_packages: Mutex<Vec<String>>,
    suffix: Mutex<String>,
}

impl DisjointLauncher {
    fn write_output(&self, text: &str) -> PathBuf {
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        let path = self.dir.join(format!("out-{n}.txt"));
        fs::write(&path, text).unwrap();
        path
    }
}

impl Launcher for DisjointLauncher {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        let args = &spec.args;
        if args.starts_with(&["cargo".to_owned(), "tree".to_owned()]) {
            return RunResult {
                exit: Some(0),
                output: self.write_output("core v0.1.0 (/t/core)|\ncards v0.1.0 (/t/cards)|\n"),
                usage: Usage::default(),
                hung: false,
            };
        }
        if args.starts_with(&["cargo".to_owned(), "test".to_owned()]) {
            self.builds.lock().unwrap().push(args.clone());
            let failed = self
                .fail_packages
                .lock()
                .unwrap()
                .iter()
                .any(|p| args.contains(p));
            return RunResult {
                exit: Some(i32::from(failed)),
                output: self.write_output(if failed { "compile error" } else { "" }),
                usage: Usage::default(),
                hung: false,
            };
        }
        let suffix = self.suffix.lock().unwrap().clone();
        let filter = args
            .iter()
            .position(|a| a == "-E")
            .and_then(|i| args.get(i + 1));
        let has = |pkg: &str| {
            (!args.contains(&"-p".to_owned()) || args.iter().any(|a| a == pkg))
                && filter.is_none_or(|f| f.contains(pkg))
        };
        let mut suites = Vec::new();
        for (pkg, tc) in [("core", "a"), ("cards", "b")] {
            if has(pkg) {
                suites.push(format!(
                    "\"{pkg}\": {{\"binary-id\": \"{pkg}\", \"binary-name\": \"{pkg}\", \
                     \"package-name\": \"{pkg}\", \"testcases\": {{\"{tc}{suffix}\": \
                     {{\"ignored\": false, \"filter-match\": {{\"status\": \"matches\"}}}}}}}}"
                ));
            }
        }
        RunResult {
            exit: Some(0),
            output: self.write_output(&format!("{{\"rust-suites\": {{{}}}}}\n", suites.join(", "))),
            usage: Usage::default(),
            hung: false,
        }
    }
}

fn write_workspace(world: &World) {
    let files = [
        ("game/Cargo.toml", "[workspace]\n"),
        ("game/Cargo.lock", "version = 4\n"),
        ("game/core/Cargo.toml", "[package]\n"),
        ("game/core/src/lib.rs", "pub fn core() {}\n"),
        ("game/cards/Cargo.toml", "[package]\n"),
        ("game/cards/src/lib.rs", CARDS_V1),
    ];
    for (path, text) in files {
        let file = world.dir.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
        let c = if path == "game/cards/src/lib.rs" {
            'b'
        } else {
            'a'
        };
        world
            .git
            .set_object(path, Oid::new(c.to_string().repeat(40)).unwrap());
    }
    for (dir, c) in [("game", 'b'), ("game/cards", 'b'), ("game/core", 'a')] {
        world
            .git
            .set_object(dir, Oid::new(c.to_string().repeat(40)).unwrap());
    }
}

fn workspace_trees(world: &World) -> FakeTrees {
    let package = |name: &str, deps: &[&str]| ignite_core::inputs::Package {
        name: name.to_owned(),
        dir: format!("game/{name}"),
        dep_dirs: deps.iter().map(|d| format!("game/{d}")).collect(),
        runtime_dep_dirs: deps.iter().map(|d| format!("game/{d}")).collect(),
        workspace: "game".to_owned(),
        root: "game".to_owned(),
    };
    let mut trees = FakeTrees::new(&world.dir, &[]);
    trees.tracked = [
        "game/Cargo.toml",
        "game/Cargo.lock",
        "game/core/Cargo.toml",
        "game/core/src/lib.rs",
        "game/cards/Cargo.toml",
        "game/cards/src/lib.rs",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    trees.graph = CrateGraph {
        packages: vec![package("core", &[]), package("cards", &["core"])],
    };
    trees
}

fn change_file(world: &World, path: &str, dir: &str, text: &str, version: char) {
    let file = world.dir.join(path);
    fs::write(file, text).unwrap();
    let oid = Oid::new(version.to_string().repeat(40)).unwrap();
    world.git.set_object(path, oid.clone());
    world.git.set_object(dir, oid.clone());
    world.git.set_object("game", oid);
}

fn disjoint_world() -> (
    World,
    Context,
    Arc<Checks>,
    Arc<BuildManager>,
    Arc<DisjointLauncher>,
) {
    let manifest = r#"
[product.tests]
compiles = true
dir = "game"
build = "cargo test --no-run {packages}"
inputs = ["crate-closure"]
outputs = ["target"]

[family.core-tests]
kind = "regression"
adapter = "nextest"
platforms = ["macos"]
needs = ["tests"]
list_needs = ["tests"]
list = "cargo nextest list {packages} --message-format json -E package(core)"
run = "cargo nextest run {packages} --message-format libtest-json-plus"
inputs = ["crate-closure"]
listing_ignores_comments = true

[family.cards-tests]
kind = "regression"
adapter = "nextest"
platforms = ["macos"]
needs = ["tests"]
list_needs = ["tests"]
list = "cargo nextest list {packages} --message-format json -E package(cards)"
run = "cargo nextest run {packages} --message-format libtest-json-plus"
inputs = ["crate-closure"]
listing_ignores_comments = true
"#;
    workspace(manifest)
}

pub(super) fn workspace(
    manifest: &str,
) -> (
    World,
    Context,
    Arc<Checks>,
    Arc<BuildManager>,
    Arc<DisjointLauncher>,
) {
    let world = world(manifest, &[], FakeHistory::default());
    write_workspace(&world);
    fs::create_dir_all(world.dir.join("target")).unwrap();
    fs::write(world.dir.join("target/tests"), "binary").unwrap();
    let launcher = Arc::new(DisjointLauncher {
        dir: world.dir.clone(),
        next: AtomicU64::new(0),
        builds: Mutex::default(),
        fail_packages: Mutex::default(),
        suffix: Mutex::new("1".into()),
    });
    let builds = Arc::new(BuildManager::new(
        BuildSettings {
            manifest: world.checks.settings.manifest.clone().into(),
            checks: world.ctx.config.repository.checks.clone(),
            records: world.dir.join("build-records"),
            cores: 2,
            class: Class::Tip,
            ignite: PathBuf::new(),
            shims: world.dir.join("shims"),
        },
        launcher.clone(),
        world.git.clone(),
        Arc::new(workspace_trees(&world)),
    ));
    let ctx = Context {
        launcher: launcher.clone(),
        builds: builds.clone(),
        ..world.ctx.clone()
    };
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        workspace_trees(&world),
    );
    (world, ctx, checks, builds, launcher)
}

#[test]
fn disjoint_family_listings_combine_into_one_cargo_test_build() {
    let (world, ctx, checks, builds, launcher) = disjoint_world();
    let tip = RunOptions {
        verb: "tip".into(),
        class: Class::Tip,
        reserve: Some(Reserve::TipRound),
        ..options(false)
    };
    let tree_id = TreeId::new("tree-01").unwrap();
    let tree = checks.open(&ctx, &tree_id).unwrap().1;
    let among: Vec<_> = checks.families().collect();

    // Seed each family's newest listing at a different revision so the next round has disjoint
    // changed packages: `core-tests` needs only `core`, `cards-tests` needs only `cards`.
    change_file(
        &world,
        "game/cards/src/lib.rs",
        "game/cards",
        CARDS_CODE,
        'c',
    );
    let core_only: Vec<_> = among
        .iter()
        .copied()
        .filter(|(n, _)| *n == "core-tests")
        .collect();
    assert_eq!(
        checks
            .prepare_among(&ctx, &tree, &core_only, &tip, &mut CheckRun::default())
            .len(),
        1
    );
    change_file(
        &world,
        "game/core/src/lib.rs",
        "game/core",
        "pub fn core() { let _ = 2; }\n",
        'c',
    );
    change_file(&world, "game/cards/src/lib.rs", "game/cards", CARDS_V1, 'b');
    let cards_only: Vec<_> = among
        .iter()
        .copied()
        .filter(|(n, _)| *n == "cards-tests")
        .collect();
    assert_eq!(
        checks
            .prepare_among(&ctx, &tree, &cards_only, &tip, &mut CheckRun::default())
            .len(),
        1
    );
    launcher.builds.lock().unwrap().clear();

    // Move to the state where each family has one disjoint changed package.
    change_file(
        &world,
        "game/cards/src/lib.rs",
        "game/cards",
        CARDS_CODE,
        'c',
    );
    *launcher.suffix.lock().unwrap() = "2".into();
    let mut run = CheckRun::default();
    let prepared = checks.prepare_among(&ctx, &tree, &among, &tip, &mut run);
    assert!(
        run.incomplete_families.is_empty() && run.listing_build_failures.is_empty(),
        "{run:?}"
    );
    let mut listed: Vec<String> = prepared
        .iter()
        .flat_map(|p| p.keyed.iter().map(|k| k.listed.check.to_string()))
        .collect();
    listed.sort();
    assert_eq!(listed, ["cards-tests:cards::b2", "core-tests:core::a2"]);
    assert_eq!(
        *launcher.builds.lock().unwrap(),
        [vec![
            "cargo", "test", "--no-run", "-p", "cards", "-p", "core"
        ]]
    );
    assert!(builds.current(&tree_id, "tests", &["core".to_owned()]));
    assert!(builds.current(&tree_id, "tests", &["cards".to_owned()]));
}

#[test]
fn failed_disjoint_listing_union_keeps_failure_isolated() {
    let (world, ctx, checks, builds, launcher) = disjoint_world();
    let tip = RunOptions {
        verb: "tip".into(),
        class: Class::Tip,
        reserve: Some(Reserve::TipRound),
        ..options(false)
    };
    let tree_id = TreeId::new("tree-01").unwrap();
    let tree = checks.open(&ctx, &tree_id).unwrap().1;
    *launcher.fail_packages.lock().unwrap() = vec!["cards".to_owned()];
    change_file(
        &world,
        "game/core/src/lib.rs",
        "game/core",
        "pub fn core() { let _ = 3; }\n",
        'd',
    );
    change_file(
        &world,
        "game/cards/src/lib.rs",
        "game/cards",
        "pub fn exile() { let _ = 3; }\n",
        'd',
    );
    *launcher.suffix.lock().unwrap() = "3".into();
    let scopes = BTreeMap::from([
        ("core-tests".to_owned(), vec!["core".to_owned()]),
        ("cards-tests".to_owned(), vec!["cards".to_owned()]),
    ]);
    let mut run = CheckRun::default();
    let prepared = checks.prepare_scoped(
        &ctx,
        &tree,
        &["core-tests", "cards-tests"],
        &scopes,
        &tip,
        &mut run,
    );
    assert_eq!(
        prepared.len(),
        1,
        "run={run:?} builds={:?}",
        launcher.builds.lock().unwrap()
    );
    assert_eq!(prepared[0].family, "core-tests");
    assert_eq!(
        run.listing_build_failures,
        [("cards-tests".to_owned(), "tests".to_owned())]
    );
    assert!(builds.current(&tree_id, "tests", &["core".to_owned()]));
    assert!(!builds.current(&tree_id, "tests", &["cards".to_owned()]));
}
