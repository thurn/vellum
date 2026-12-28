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

/// Compiler invocations and nextest listings in the gate after testing the dependent package.
pub(super) fn after_focused_test(edit_dependency: bool) -> [usize; 2] {
    use crate::checks::verbs::TestVerb;

    let packages = &["core", "cards", "ui"];
    let (world, mut ctx, _, _, compiler) = staged_builds::workspace_with_packages(SCOPED, packages);
    let restart = || {
        let mut trees = staged_builds::workspace_trees_packages(&world, packages);
        trees.changed = vec!["game/cards/src/lib.rs".into()];
        let local = ignite_store::local::open(&world.dir.join("local.db")).unwrap();
        daemon(&world, local, trees)
    };
    ctx.config.gate.zero_extra_builds = true;
    ctx.config.gate.threshold = 0.0;
    fs::create_dir_all(world.dir.join("target/debug/deps")).unwrap();
    let counts = || {
        [&compiler.builds, &compiler.lists].map(|calls| {
            let calls = std::mem::take(&mut *calls.lock().unwrap());
            for args in &calls {
                assert!(
                    args.windows(2).any(|pair| pair == ["-p", "cards"]),
                    "{args:?}"
                );
                assert!(!args.contains(&"core".to_owned()), "{args:?}");
            }
            calls.len()
        })
    };
    let verb = TestVerb {
        checks: restart(),
        express: None,
    };
    let reply = verb.run(&ctx, &named::test_request(&world, &["rs:cards::b1"]));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(counts(), [1, 1]);
    drop(verb);
    // The cloud gate has its own check runner, with only the local database in common.
    let checks = restart();
    assert!(checks.latest_listing("rs").is_none());
    if edit_dependency {
        change_file(
            &world,
            "game/core/src/lib.rs",
            Some("game/core"),
            "pub fn changed() {}",
            'f',
        );
    }
    let gate = checks.gate(&ctx, &TreeId::new("tree-01").unwrap(), &landing());
    assert!(gate.run.passed(), "{gate:?}");
    assert_eq!(gate.run.outcomes, [(name("rs:cards::b1"), Outcome::Pass)]);
    counts()
}
