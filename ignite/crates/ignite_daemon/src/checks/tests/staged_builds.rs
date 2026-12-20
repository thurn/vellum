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
    pub(super) packages: Vec<String>,
    pub(super) builds: Mutex<Vec<Vec<String>>>,
    pub(super) fail_packages: Mutex<Vec<String>>,
    pub(super) solo_feature: Mutex<BTreeMap<String, String>>,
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
            let selected: Vec<&String> = args
                .windows(2)
                .filter_map(|pair| (pair[0] == "-p").then_some(&pair[1]))
                .collect();
            let solo = (selected.len() == 1).then(|| selected[0].as_str());
            let solo_feature = self.solo_feature.lock().unwrap();
            let mut tree_out = String::new();
            for pkg in &self.packages {
                if !selected.is_empty() && !selected.iter().any(|s| s.as_str() == pkg) {
                    continue;
                }
                let feat = solo
                    .filter(|name| *name == pkg)
                    .and_then(|name| solo_feature.get(name))
                    .map_or("", String::as_str);
                let _ = writeln!(tree_out, "{pkg} v0.1.0 (/t/{pkg})|{feat}");
            }
            return RunResult {
                exit: Some(0),
                output: self.write_output(&tree_out),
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

fn write_workspace_packages(world: &World, packages: &[&str]) {
    let mut files = vec![
        (
            "game/Cargo.toml".to_owned(),
            "[workspace]\n".to_owned(),
            'a',
        ),
        (
            "game/Cargo.lock".to_owned(),
            "version = 4\n".to_owned(),
            'a',
        ),
    ];
    for (idx, pkg) in packages.iter().enumerate() {
        let c = if *pkg == "cards" {
            'b'
        } else {
            char::from(b'a' + u8::try_from(idx).unwrap())
        };
        files.push((
            format!("game/{pkg}/Cargo.toml"),
            "[package]\n".to_owned(),
            c,
        ));
        let body = if *pkg == "cards" {
            CARDS_V1.to_owned()
        } else {
            format!("pub fn {pkg}() {{}}\n")
        };
        files.push((format!("game/{pkg}/src/lib.rs"), body, c));
    }
    for (path, text, c) in files {
        let file = world.dir.join(&path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
        world
            .git
            .set_object(&path, Oid::new(c.to_string().repeat(40)).unwrap());
    }
    world
        .git
        .set_object("game", Oid::new("b".repeat(40)).unwrap());
    for (idx, pkg) in packages.iter().enumerate() {
        let c = if *pkg == "cards" {
            'b'
        } else {
            char::from(b'a' + u8::try_from(idx).unwrap())
        };
        world.git.set_object(
            &format!("game/{pkg}"),
            Oid::new(c.to_string().repeat(40)).unwrap(),
        );
    }
}

fn workspace_trees_packages(world: &World, packages: &[&str]) -> FakeTrees {
    let package = |name: &str, deps: &[&str]| ignite_core::inputs::Package {
        name: name.to_owned(),
        dir: format!("game/{name}"),
        dep_dirs: deps.iter().map(|d| format!("game/{d}")).collect(),
        runtime_dep_dirs: deps.iter().map(|d| format!("game/{d}")).collect(),
        workspace: "game".to_owned(),
        root: "game".to_owned(),
    };
    let mut trees = FakeTrees::new(&world.dir, &[]);
    trees.tracked = vec!["game/Cargo.toml".to_owned(), "game/Cargo.lock".to_owned()];
    for pkg in packages {
        trees.tracked.push(format!("game/{pkg}/Cargo.toml"));
        trees.tracked.push(format!("game/{pkg}/src/lib.rs"));
    }
    trees.graph = CrateGraph {
        packages: packages
            .iter()
            .map(|pkg| {
                let deps: &[&str] = if *pkg == "cards" { &["core"] } else { &[] };
                package(pkg, deps)
            })
            .collect(),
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
    workspace_with_packages(manifest, &["core", "cards"])
}

pub(super) fn workspace_with_packages(
    manifest: &str,
    packages: &[&str],
) -> (
    World,
    Context,
    Arc<Checks>,
    Arc<BuildManager>,
    Arc<DisjointLauncher>,
) {
    let world = world(manifest, &[], FakeHistory::default());
    write_workspace_packages(&world, packages);
    fs::create_dir_all(world.dir.join("target")).unwrap();
    fs::write(world.dir.join("target/tests"), "binary").unwrap();
    let launcher = Arc::new(DisjointLauncher {
        dir: world.dir.clone(),
        next: AtomicU64::new(0),
        packages: packages.iter().map(|p| (*p).to_owned()).collect(),
        builds: Mutex::default(),
        fail_packages: Mutex::default(),
        solo_feature: Mutex::default(),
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
        Arc::new(workspace_trees_packages(&world, packages)),
    ));
    let ctx = Context {
        launcher: launcher.clone(),
        builds: builds.clone(),
        ..world.ctx.clone()
    };
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        workspace_trees_packages(&world, packages),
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

fn overlap_world() -> (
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

[product.tests-alt]
compiles = true
dir = "game"
build = "cargo test --no-run --features extra {packages}"
inputs = ["crate-closure"]
outputs = ["target"]
"#;
    workspace_with_packages(manifest, &["core", "cards", "rules", "ui"])
}

fn tip_for() -> ignite_core::traits::BuildFor {
    ignite_core::traits::BuildFor {
        class: Class::Tip,
        ticket: None,
        session: None,
        retry_failure: false,
        reserve: Some(Reserve::TipRound),
        family: None,
    }
}

#[test]
fn overlapping_package_sequences_reuse_covered_packages_and_narrow_new_ones() {
    let (_world, _ctx, _checks, builds, launcher) = overlap_world();
    let tree = TreeId::new("tree-01").unwrap();
    let who = tip_for();
    let pkgs = |names: &[&str]| names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();

    // 1. Pair [core, cards] + [cards, rules] -> one combined build of 3 packages.
    assert!(matches!(
        builds.ensure_pair(
            &tree,
            "tests",
            &pkgs(&["core", "cards"]),
            &pkgs(&["cards", "rules"]),
            &who
        ),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    // 2. Second member of the pair is already current.
    assert_eq!(
        builds.ensure_for(&tree, "tests", &pkgs(&["cards", "rules"]), &who),
        ignite_core::traits::BuildResult::Current
    );
    // 3. Another subset of the combined build is already current.
    assert_eq!(
        builds.ensure_for(&tree, "tests", &pkgs(&["core", "rules"]), &who),
        ignite_core::traits::BuildResult::Current
    );
    // 4. Overlapping selection adds `ui`: only `ui` compiles, not `rules`.
    assert!(matches!(
        builds.ensure_for(&tree, "tests", &pkgs(&["rules", "ui"]), &who),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    // 5. Cross-build subset [core, ui] is covered across builds 1 and 4 -> no build.
    assert_eq!(
        builds.ensure_for(&tree, "tests", &pkgs(&["core", "ui"]), &who),
        ignite_core::traits::BuildResult::Current
    );
    assert!(builds.current(&tree, "tests", &pkgs(&["core", "ui"])));
    assert_eq!(
        builds.selected(&tree, "tests", &pkgs(&["core", "ui"])),
        pkgs(&["core", "ui"])
    );
    assert_eq!(
        *launcher.builds.lock().unwrap(),
        [
            vec![
                "cargo", "test", "--no-run", "-p", "cards", "-p", "core", "-p", "rules"
            ],
            vec!["cargo", "test", "--no-run", "-p", "ui"],
        ]
    );
}

#[test]
fn paired_overlapping_additions_compile_only_the_uncovered_packages() {
    let (_world, _ctx, _checks, builds, launcher) = overlap_world();
    let tree = TreeId::new("tree-01").unwrap();
    let who = tip_for();
    let pkgs = |names: &[&str]| names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();

    assert!(matches!(
        builds.ensure_pair(&tree, "tests", &pkgs(&["core"]), &pkgs(&["cards"]), &who),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    assert!(matches!(
        builds.ensure_pair(
            &tree,
            "tests",
            &pkgs(&["core", "rules"]),
            &pkgs(&["cards", "ui"]),
            &who
        ),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    assert_eq!(
        builds.ensure_for(&tree, "tests", &pkgs(&["cards", "ui"]), &who),
        ignite_core::traits::BuildResult::Current
    );
    assert_eq!(
        *launcher.builds.lock().unwrap(),
        [
            vec!["cargo", "test", "--no-run", "-p", "cards", "-p", "core"],
            vec!["cargo", "test", "--no-run", "-p", "rules", "-p", "ui"],
        ]
    );
}

#[test]
fn changed_inputs_missing_outputs_incompatible_requests_and_expired_lease_do_not_reuse_stale_builds()
 {
    let (world, _ctx, _checks, builds, launcher) = overlap_world();
    let tree = TreeId::new("tree-01").unwrap();
    let who = tip_for();
    let pkgs = |names: &[&str]| names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();

    assert!(matches!(
        builds.ensure_pair(
            &tree,
            "tests",
            &pkgs(&["core", "cards"]),
            &pkgs(&["rules"]),
            &who
        ),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    assert!(builds.current(&tree, "tests", &pkgs(&["core", "rules"])));

    // 1. Incompatible product (different flags/features) cannot reuse `tests`.
    assert!(!builds.current(&tree, "tests-alt", &pkgs(&["core"])));
    assert!(matches!(
        builds.ensure_for(&tree, "tests-alt", &pkgs(&["core"]), &who),
        ignite_core::traits::BuildResult::Built { .. }
    ));

    // 2. Diverging features on a narrowed subset (`ui` alone) refuse narrowing and build the full selection.
    launcher
        .solo_feature
        .lock()
        .unwrap()
        .insert("ui".to_owned(), "extra".to_owned());
    launcher.builds.lock().unwrap().clear();
    assert!(matches!(
        builds.ensure_for(&tree, "tests", &pkgs(&["rules", "ui"]), &who),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    assert_eq!(
        *launcher.builds.lock().unwrap(),
        [vec!["cargo", "test", "--no-run", "-p", "rules", "-p", "ui"]]
    );
    launcher.solo_feature.lock().unwrap().clear();

    // 3. Missing outputs invalidate coverage even though stamps are still in memory.
    fs::remove_file(world.dir.join("target/tests")).unwrap();
    assert!(!builds.current(&tree, "tests", &pkgs(&["core", "rules"])));
    launcher.builds.lock().unwrap().clear();
    assert!(matches!(
        builds.ensure_for(&tree, "tests", &pkgs(&["core", "rules"]), &who),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    assert_eq!(
        *launcher.builds.lock().unwrap(),
        [vec![
            "cargo", "test", "--no-run", "-p", "core", "-p", "rules"
        ]]
    );
    fs::write(world.dir.join("target/tests"), "binary").unwrap();

    // 4. Changed inputs invalidate coverage for the edited package.
    change_file(
        &world,
        "game/core/src/lib.rs",
        "game/core",
        "pub fn core() { let _ = 9; }\n",
        'e',
    );
    assert!(!builds.current(&tree, "tests", &pkgs(&["core", "rules"])));
    launcher.builds.lock().unwrap().clear();
    assert!(matches!(
        builds.ensure_for(&tree, "tests", &pkgs(&["core", "rules"]), &who),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    assert_eq!(
        *launcher.builds.lock().unwrap(),
        [vec!["cargo", "test", "--no-run", "-p", "core"]]
    );

    // 5. Expired / reclaimed tree lease forgets held builds so nothing stale is reused.
    assert!(builds.current(&tree, "tests", &pkgs(&["core", "rules"])));
    builds.forget(&tree);
    assert!(!builds.current(&tree, "tests", &pkgs(&["core", "rules"])));
    launcher.builds.lock().unwrap().clear();
    assert!(matches!(
        builds.ensure_for(&tree, "tests", &pkgs(&["core", "rules"]), &who),
        ignite_core::traits::BuildResult::Built { .. }
    ));
    assert_eq!(
        *launcher.builds.lock().unwrap(),
        [vec![
            "cargo", "test", "--no-run", "-p", "core", "-p", "rules"
        ]]
    );
}
