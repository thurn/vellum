//! What a landing lists and builds again after its tip moved.

use super::*;

/// On December 27, 2026, three landings of changes to one workspace lost passes to a moved
/// staging, and every pass listed the same packages again. A pass now takes the listing of the
/// pass before it when no landed commit touched what the listing reads.
#[test]
fn a_moved_tip_lists_and_builds_again_only_when_the_listed_inputs_changed() {
    let packages = &["core", "cards", "ui"];
    let (world, mut ctx, _, _, compiler) = staged_builds::workspace_with_packages(SCOPED, packages);
    let trees = staged_builds::workspace_trees_packages(&world, packages);
    let checks = scoped_gate(&world, &mut ctx, trees);
    fs::create_dir_all(world.dir.join("target/debug/deps")).unwrap();
    let tree = TreeId::new("tree-01").unwrap();
    // How many builds, listings and test runs a pass starts, and the checks it judged.
    let pass = || {
        let gate = checks.gate(&ctx, &tree, &landing());
        assert!(gate.run.passed(), "{gate:?}");
        let mut judged: Vec<_> = gate.run.outcomes.into_iter().map(|(c, _)| c).collect();
        judged.sort();
        assert_eq!(judged, [name("rs:cards::b1"), name("rs:core::a1")]);
        [&compiler.builds, &compiler.lists, &compiler.test_runs]
            .map(|calls| std::mem::take(&mut *calls.lock().unwrap()).len())
    };
    assert_eq!(pass(), [1, 1, 2]);

    // The tip moved without touching the workspace.
    change_file(&world, "notes.txt", None, "theirs", 'e');
    assert_eq!(pass(), [0, 0, 0]);

    // The tip moved and brought a change to a package that both test packages read.
    change_file(
        &world,
        "game/core/src/lib.rs",
        Some("game/core"),
        "pub fn changed() {}",
        'f',
    );
    assert_eq!(pass(), [1, 1, 2]);
    assert_eq!(pass(), [0, 0, 0]);
}
