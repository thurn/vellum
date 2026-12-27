//! Declared listing files control discovery independently of each check's result key.

use super::*;

fn declared_world(extra: &str) -> World {
    let manifest = MANIFEST.replace(
        r#"list = "lister""#,
        &format!("list = \"lister\"\nlist_inputs = [\"src/**/*.py\", \"src/a.py\"]\n{extra}"),
    );
    let mut world = world(&manifest, &[], FakeHistory::default());
    world.ctx.config.gate.zero_extra_builds = true;
    *world.launcher.listing.lock().unwrap() = "{\"check\": \"unit:a\"}\n".to_owned();
    fs::create_dir_all(world.dir.join("src")).unwrap();
    fs::write(world.dir.join("src/a.py"), "base").unwrap();
    world
}

/// Reopen the database each time with a new daemon's view of the tracked and untracked paths.
fn list(world: &World, paths: &[&str], expected: usize) {
    let mut trees = FakeTrees::new(&world.dir, &[]);
    trees.tracked = paths.iter().map(|s| (*s).to_owned()).collect();
    let checks = daemon(world, open_local(&local_file(world)), trees);
    let result = run_on(&checks, world, &["unit:a"]);
    assert!(result.passed(), "{result:?}");
    assert_eq!(world.launcher.commands("lister").len(), expected);
}

#[test]
fn only_declared_names_and_bytes_invalidate_a_listing_after_restart() {
    let world = declared_world("");
    world.hub.set_unreachable(true);
    list(&world, &["src/a.py"], 1);
    // Unrelated implementation inputs still change the result key.
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    list(&world, &["src/a.py", "src/a.pyc", "src2/x.py"], 1);
    assert_eq!(world.launcher.commands("runner").len(), 2);
    let dir = world.dir.join("src");
    fs::write(dir.join("a.py"), "edit").unwrap();
    list(&world, &["src/a.py"], 2);
    // An untracked file has no object ID yet. Adding it, renaming it with unchanged
    // contents and removing it each give a distinct inventory from the preceding one.
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::write(dir.join("sub/new.py"), "x").unwrap();
    list(&world, &["src/a.py", "src/sub/new.py"], 3);
    list(&world, &["src/sub/new.py", "src/a.py"], 3);
    fs::rename(dir.join("sub/new.py"), dir.join("new.py")).unwrap();
    list(&world, &["src/a.py", "src/new.py"], 4);
    fs::remove_file(dir.join("new.py")).unwrap();
    // The original inventory is still present under the earlier exact key.
    list(&world, &["src/a.py"], 4);
    // A path still in the index but missing in the checkout cannot prove a hit.
    list(&world, &["src/a.py", "src/new.py"], 5);
    list(&world, &["src/a.py", "src/new.py"], 6);
}

#[test]
fn a_declared_listing_reuses_the_same_files_in_another_tree() {
    let world = declared_world("");
    list(&world, &["src/a.py"], 1);
    let other = temp_dir();
    fs::create_dir_all(other.join("src")).unwrap();
    fs::write(other.join("src/a.py"), "base").unwrap();
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        FakeTrees::new(&other, &[]),
    );
    assert!(run_on(&checks, &world, &["unit:a"]).passed());
    assert_eq!(world.launcher.commands("lister").len(), 1);
    fs::write(other.join("src/a.py"), "diff").unwrap();
    assert!(run_on(&checks, &world, &["unit:a"]).passed());
    assert_eq!(world.launcher.commands("lister").len(), 2);
}

#[test]
fn declared_listing_files_do_not_hide_digest_or_observed_inputs() {
    let world = declared_world(r#"digest_inputs = ["data/core.json"]"#);
    *world.launcher.listing.lock().unwrap() =
        "{\"check\": \"unit:a\", \"digest\":\"d1\", \"inputs\":[\"data/core.json\"]}\n".to_owned();
    let paths = ["src/a.py", "data/core.json"];
    world
        .git
        .set_object("data/core.json", Oid::new("a".repeat(40)).unwrap());
    world
        .git
        .set_object("data", Oid::new("b".repeat(40)).unwrap());
    list(&world, &paths, 1);
    list(&world, &paths, 1);
    world
        .git
        .set_object("data/core.json", Oid::new("c".repeat(40)).unwrap());
    list(&world, &paths, 2);
    world
        .git
        .set_object("data", Oid::new("d".repeat(40)).unwrap());
    list(&world, &paths, 3);
}

#[test]
fn disabling_the_gate_restores_the_original_key_with_the_declaration_still_present() {
    let mut world = declared_world("");
    let paths = ["src/a.py"];
    world.ctx.config.gate.zero_extra_builds = false;
    list(&world, &paths, 1);
    world.ctx.config.gate.zero_extra_builds = true;
    list(&world, &paths, 2);
    world
        .git
        .set_object("src", Oid::new("b".repeat(40)).unwrap());
    list(&world, &paths, 2);
    world.ctx.config.gate.zero_extra_builds = false;
    list(&world, &paths, 3);
    world
        .git
        .set_object("src", Oid::new("a".repeat(40)).unwrap());
    list(&world, &paths, 3);
}

/// A landing's second pass, after the tip changed a file that a check reads: `list` ran again
/// (2 calls) although nothing that decides the listing had changed. It now runs once, and the
/// check is selected and keyed as a fresh listing would key it.
#[test]
fn a_complete_declaration_keeps_the_listing_when_only_checked_files_change() {
    for (extra, calls) in [("", 2), ("list_inputs_complete = true", 1)] {
        let manifest = MANIFEST.replace(
            r#"list = "lister""#,
            &format!("list = \"lister\"\nlist_inputs = [\"tools/adapter.py\"]\n{extra}"),
        );
        let mut world = world(&manifest, &[], FakeHistory::default());
        world.ctx.config.gate.zero_extra_builds = true;
        *world.launcher.listing.lock().unwrap() =
            "{\"check\": \"unit:a\", \"inputs\":[\"src\"]}\n".to_owned();
        fs::create_dir_all(world.dir.join("tools")).unwrap();
        fs::write(world.dir.join("tools/adapter.py"), "narrow").unwrap();
        fs::create_dir_all(world.dir.join("src")).unwrap();
        fs::write(world.dir.join("src/a.py"), "base").unwrap();
        let paths = ["tools/adapter.py", "src/a.py"];
        world
            .git
            .set_object("tools/adapter.py", Oid::new("c".repeat(40)).unwrap());
        world
            .git
            .set_object("src/a.py", Oid::new("d".repeat(40)).unwrap());
        list(&world, &paths, 1);
        // The tip advances: a new file appears beside the checked one.
        world
            .git
            .set_object("src", Oid::new("b".repeat(40)).unwrap());
        list(&world, &paths, calls);
        assert_eq!(world.launcher.commands("runner").len(), 2, "rekeyed");
        fs::write(world.dir.join("tools/adapter.py"), "edited").unwrap();
        list(&world, &paths, calls + 1);
    }
}

/// A lint family lists one check per package but runs a build of the sources. Its listing hash
/// covered that build's inputs, so every source edit missed the hub's listing and each landing
/// listed it again (2 calls). A complete declaration reuses the hub's listing in another tree.
#[test]
fn a_complete_declaration_reuses_the_hub_listing_after_a_built_source_changes() {
    for (extra, calls) in [("", 2), ("list_inputs_complete = true\n", 1)] {
        let declared = if extra.is_empty() {
            String::new()
        } else {
            format!("list_inputs = [\"tools/adapter.py\"]\n{extra}")
        };
        let manifest = format!(
            r#"
[product.python-env]
build = "make env"
inputs = ["tools/adapter.py"]
outputs = [".venv"]

[product.lints]
build = "make lints"
inputs = ["src/**"]
outputs = ["target"]

[family.unit]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["python-env", "lints"]
list_needs = ["python-env"]
list = "lister"
run = "runner {{checks}}"
inputs = ["tools/adapter.py"]
{declared}"#
        );
        let mut world = world(&manifest, &[], FakeHistory::default());
        world.ctx.config.gate.zero_extra_builds = true;
        *world.launcher.listing.lock().unwrap() = "{\"check\": \"unit:a\"}\n".to_owned();
        let paths = ["tools/adapter.py", "src/a.rs"];
        let tree = |dir: &Path, source: &str| {
            fs::create_dir_all(dir.join("tools")).unwrap();
            fs::write(dir.join("tools/adapter.py"), "adapter").unwrap();
            fs::create_dir_all(dir.join("src")).unwrap();
            fs::write(dir.join("src/a.rs"), source).unwrap();
        };
        for path in ["tools/adapter.py", "src", "src/a.rs"] {
            world
                .git
                .set_object(path, Oid::new("a".repeat(40)).unwrap());
        }
        tree(&world.dir, "base");
        list(&world, &paths, 1);
        for path in ["src", "src/a.rs"] {
            world
                .git
                .set_object(path, Oid::new("b".repeat(40)).unwrap());
        }
        let other = temp_dir();
        tree(&other, "edit");
        let mut trees = FakeTrees::new(&other, &[]);
        trees.tracked = paths.iter().map(|s| (*s).to_owned()).collect();
        let checks = daemon(
            &world,
            ignite_store::local::open_in_memory().unwrap(),
            trees,
        );
        assert!(run_on(&checks, &world, &["unit:a"]).passed());
        assert_eq!(world.launcher.commands("lister").len(), calls, "{extra}");
    }
}

const CLOSED_CHECK_INPUTS_MANIFEST: &str = r#"
[product.player]
build = "make player"
inputs = ["engine/src/**", "data/store.tsv"]
outputs = ["engine/target"]

[family.plays]
kind = "regression"
adapter = "jsonl"
platforms = "any"
needs = ["player"]
list = "lister"
listing_ignores_comments = true
run = "runner {checks}"
digest_inputs = ["engine/src/**", "data/store.tsv", "decks/**"]
inputs = ["tools/adapter.py"]
check_inputs = ["data/ui/fixtures.json", "cards", "decks"]
"#;

const CLOSED_CHECK_INPUTS_TRACKED: &[&str] = &[
    "cards/alpha/bolt.rs",
    "client/render/tests/gpu_timer.rs",
    "data/store.tsv",
    "data/ui/corpus.txt",
    "data/ui/fixtures.json",
    "decks/aggro.txt",
    "engine/src/lib.rs",
    "tools/adapter.py",
];

const CLOSED_CHECK_INPUTS_LISTING: &str = concat!(
    "{\"check\":\"plays:bolt/cast/yours\",\"digest\":\"d1\"}\n",
    "{\"check\":\"plays:bolt/cast/theirs\",\"digest\":\"d2\"}\n",
    "{\"check\":\"plays:bolt/panic/yours\",\"digest\":\"d3\"}\n",
    "{\"check\":\"plays:fixtures/opening/yours\",\"inputs\":[\"data/ui/fixtures.json\",\"cards\",\"decks\"]}\n",
);

fn closed_check_inputs_world() -> World {
    let world = world(CLOSED_CHECK_INPUTS_MANIFEST, &[], FakeHistory::default());
    *world.launcher.listing.lock().unwrap() = CLOSED_CHECK_INPUTS_LISTING.to_owned();
    let base = Oid::new("a".repeat(40)).unwrap();
    for path in CLOSED_CHECK_INPUTS_TRACKED.iter().copied().chain([
        "cards",
        "data/ui",
        "decks",
        "engine/src",
    ]) {
        world.git.set_object(path, base.clone());
    }
    write_plays_sources(&world.dir);
    world
}

fn write_plays_sources(dir: &Path) {
    for (rel, body) in [
        ("cards/alpha/bolt.rs", "pub fn bolt() {}\n"),
        ("engine/src/lib.rs", "pub fn run() {}\n"),
    ] {
        let full = dir.join(rel);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, body).unwrap();
    }
}

fn apply_unrelated_edits(world: &World) {
    let unrelated = Oid::new("b".repeat(40)).unwrap();
    world
        .git
        .set_object("client/render/tests/gpu_timer.rs", unrelated.clone());
    world
        .git
        .set_object("data/ui/corpus.txt", unrelated.clone());
    world.git.set_object("data/ui", unrelated);
}

fn plays_daemon(world: &World, dir: &Path, changed: &[&str]) -> Arc<Checks> {
    let mut trees = FakeTrees::new(dir, changed);
    trees.tracked = CLOSED_CHECK_INPUTS_TRACKED
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
    daemon(world, ignite_store::local::open_in_memory().unwrap(), trees)
}

fn prepare_plays(
    world: &World,
    dir: &Path,
    changed: &[&str],
) -> Vec<(
    CheckName,
    Option<String>,
    ignite_core::protocol::hub::ResultKey,
)> {
    let checks = plays_daemon(world, dir, changed);
    let tree_id = TreeId::new("tree-01").unwrap();
    let (_, open) = checks.open(&world.ctx, &tree_id).unwrap();
    let mut run = CheckRun::default();
    let prepared = checks.prepare(&world.ctx, &open, &["plays"], &options(true), &mut run);
    assert_eq!(prepared.len(), 1);
    assert!(prepared[0].broken.is_empty(), "{:?}", prepared[0].broken);
    prepared[0]
        .keyed
        .iter()
        .map(|k| {
            (
                k.listed.check.clone(),
                k.listed.digest.clone(),
                k.key.clone(),
            )
        })
        .collect()
}

/// A family declaring a closed `check_inputs` set hashes each check's file inputs directly
/// without widening them to their parent directory. Editing an unrelated client test and an
/// unrelated sibling file in the fixture file's directory reuses the complete listing across
/// trees with identical ordered checks, digests and keys, while any real input edit relists.
#[test]
fn closed_check_inputs_reuse_listing_across_unrelated_sibling_and_client_edits() {
    let world = closed_check_inputs_world();
    let first = prepare_plays(&world, &world.dir, &[]);
    assert_eq!(world.launcher.commands("lister").len(), 1);

    // Apply both unrelated edits: a client test file and a sibling file inside `data/ui/`,
    // which changes the `data/ui` directory tree object ID.
    apply_unrelated_edits(&world);
    let other = temp_dir();
    write_plays_sources(&other);
    let unrelated_paths = ["client/render/tests/gpu_timer.rs", "data/ui/corpus.txt"];

    // A second tree with an empty local cache reuses the hub's listing with 0 new lister calls.
    let reused = prepare_plays(&world, &other, &unrelated_paths);
    assert_eq!(world.launcher.commands("lister").len(), 1);
    assert_eq!(reused, first);

    // Compare against a cold run on the exact same edited state: ordered checks, digests and
    // keys must be identical.
    let cold_world = closed_check_inputs_world();
    apply_unrelated_edits(&cold_world);
    let cold = prepare_plays(&cold_world, &other, &unrelated_paths);
    assert_eq!(cold_world.launcher.commands("lister").len(), 1);
    assert_eq!(reused, cold);

    // Gate scoping with the kept listing also leaves `plays` out of scope for the two edits.
    let checks = plays_daemon(&world, &other, &unrelated_paths);
    let gated = checks.gate(
        &world.ctx,
        &TreeId::new("tree-01").unwrap(),
        &RunOptions {
            verb: "land".to_owned(),
            class: Class::Land,
            stage: ignite_core::protocol::hub::RunStage::Gate,
            rerun: false,
            ticket: Some("tk.1".parse().unwrap()),
            session: None,
            reserve: None,
        },
    );
    assert_eq!(gated.run.out_of_scope, ["plays"]);
    assert_eq!(world.launcher.commands("lister").len(), 1);

    // Changing any real input still forces a fresh listing.
    world
        .git
        .set_object("data/ui/fixtures.json", Oid::new("c".repeat(40)).unwrap());
    prepare_plays(&world, &other, &["data/ui/fixtures.json"]);
    assert_eq!(world.launcher.commands("lister").len(), 2);

    fs::write(
        other.join("cards/alpha/bolt.rs"),
        "pub fn bolt() { let _ = 1; }\n",
    )
    .unwrap();
    world
        .git
        .set_object("cards/alpha/bolt.rs", Oid::new("d".repeat(40)).unwrap());
    world
        .git
        .set_object("cards", Oid::new("d".repeat(40)).unwrap());
    prepare_plays(&world, &other, &["cards/alpha/bolt.rs"]);
    assert_eq!(world.launcher.commands("lister").len(), 3);

    world
        .git
        .set_object("data/store.tsv", Oid::new("e".repeat(40)).unwrap());
    prepare_plays(&world, &other, &["data/store.tsv"]);
    assert_eq!(world.launcher.commands("lister").len(), 4);

    fs::write(
        other.join("engine/src/lib.rs"),
        "pub fn run() { let _ = 1; }\n",
    )
    .unwrap();
    world
        .git
        .set_object("engine/src/lib.rs", Oid::new("f".repeat(40)).unwrap());
    prepare_plays(&world, &other, &["engine/src/lib.rs"]);
    assert_eq!(world.launcher.commands("lister").len(), 5);

    world
        .git
        .set_object("tools/adapter.py", Oid::new("1".repeat(40)).unwrap());
    prepare_plays(&world, &other, &["tools/adapter.py"]);
    assert_eq!(world.launcher.commands("lister").len(), 6);
}
