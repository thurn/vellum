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
