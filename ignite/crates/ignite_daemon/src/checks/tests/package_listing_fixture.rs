//! A listed three-member workspace and edits to its inputs.

use super::*;

/// [`workspace_world`] with a third member, `tools`, that depends on neither `core` nor `cards`
/// (`cards` depends on `core`), after the landing gate has listed every family once.
pub(super) fn three_member_world() -> (World, Arc<Checks>) {
    let world = world(PACKAGES, &[], FakeHistory::default());
    write_workspace(&world, CARDS_V1, 'b');
    for (path, text) in [
        ("game/tools/Cargo.toml", "[package]\n"),
        ("game/tools/src/lib.rs", "pub fn tools() {}\n"),
    ] {
        let file = world.dir.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
        world
            .git
            .set_object(path, Oid::new("a".repeat(40)).unwrap());
    }
    world
        .git
        .set_object("game/tools", Oid::new("a".repeat(40)).unwrap());
    *world.launcher.listing.lock().unwrap() = both_packages();
    let mut trees = workspace_trees(&world, &["game/tools/Cargo.toml", "game/tools/src/lib.rs"]);
    trees.graph.packages.push(ignite_core::inputs::Package {
        name: "tools".to_owned(),
        dir: "game/tools".to_owned(),
        target_dirs: Vec::new(),
        dep_dirs: Vec::new(),
        runtime_dep_dirs: Vec::new(),
        workspace: "game".to_owned(),
        root: "game".to_owned(),
    });
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        trees,
    );
    gate_listing(&world, &checks);
    (world, checks)
}

/// Gives `path` new text and a new object ID, and `dir`, the directory git hashes it under
/// (when any), a new object ID too.
pub(super) fn change_file(world: &World, path: &str, dir: Option<&str>, text: &str, version: char) {
    fs::write(world.dir.join(path), text).unwrap();
    world.git.set_worktree_file(path, text);
    let oid = Oid::new(version.to_string().repeat(40)).unwrap();
    world.git.set_object(path, oid.clone());
    if let Some(dir) = dir {
        world.git.set_object(dir, oid);
    }
}

/// What the tree can reuse of the `rs` family's newest listing: `None` for a whole listing,
/// `Some(vec![])` for the listing as it is, otherwise the packages to list again.
pub(super) fn changed_packages(world: &World, checks: &Checks) -> Option<Vec<String>> {
    let (checks, tree) = checks
        .open(&world.ctx, &TreeId::new("tree-01").unwrap())
        .unwrap();
    let family = checks
        .families()
        .find(|(name, _)| *name == "rs")
        .unwrap()
        .1
        .clone();
    match checks.reuse(&world.ctx, &tree, "rs", &family)? {
        Reuse::Whole(_) => Some(Vec::new()),
        Reuse::Partial { changed, .. } | Reuse::Named { changed, .. } => Some(changed),
    }
}
