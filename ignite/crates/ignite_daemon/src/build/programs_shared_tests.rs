//! A landing, tip or idle check takes the programs that another tree built from the same inputs.

use ignite_core::protocol::Class;

use super::*;
use crate::steps::{Activity, Kind, Steps, Work};

fn landing() -> Arc<Activity> {
    let work = Work {
        class: Some(Class::Land),
        ..Work::default()
    };
    Steps::new(Arc::new(ignite_core::time::SystemClock)).begin(Kind::Verb("land".to_owned()), work)
}

/// Asks for the programs in `tree` as a landing does.
fn gate(f: &Fixture, tree: &TreeId) -> thread::JoinHandle<BuildResult> {
    let (manager, tree) = (Arc::clone(&f.manager), tree.clone());
    thread::spawn(move || {
        let activity = landing();
        let _entered = activity.enter();
        manager.ensure(&tree, "programs", &[])
    })
}

/// Two landings check the same commit in two trees. The second asks while the first compiles,
/// and waits for cores. It used to compile the same inputs too, because it had looked for the
/// first one's programs only before it queued. A card or rule that changed is still built.
#[test]
fn a_program_waiting_for_cores_uses_the_one_another_tree_built_meanwhile() {
    for (case, share, same, builds) in [
        ("equal inputs", true, true, 1),
        ("a changed rule", true, false, 2),
        ("programs of one tree", false, true, 2),
    ] {
        let (f, first, first_path, second, second_path) = paired_program_trees_in(share, true);
        write_tool(&first_path, "first");
        let ahead = gate(&f, &first);
        f.launcher.wait_for(|s| s.active == 1);
        f.launcher.with(|s| s.cores_busy = true);
        if !same {
            f.set_program_input('2');
        }
        let behind = gate(&f, &second);
        f.launcher.wait_for(|s| s.queued == 1);
        if !same {
            // The first tree keeps the older commit until its build has ended.
            f.set_program_input('1');
        }
        f.launcher.release_one();
        assert!(matches!(ahead.join().unwrap(), BuildResult::Built { .. }));
        if !same {
            f.set_program_input('2');
        }
        write_tool(&second_path, "second");
        f.launcher.with(|s| s.granted = 1);
        f.launcher.release_one(); // Lets a build of the second tree end.

        let result = behind.join().unwrap();
        assert_eq!(result == BuildResult::Current, builds == 1, "{case}");
        assert_eq!(f.launched_builds(), builds, "{case}");
        let ran = tool_contents_for_check(&second_path);
        assert_eq!(ran, if builds == 1 { "first" } else { "second" }, "{case}");
        assert!(f.manager.current(&second, "programs", &[]), "{case}");
    }
}

/// The second tree's directories are taken by a build of another product, which is still running
/// when the first tree's programs are ready. The landing does not wait for it to end.
#[test]
fn a_program_waiting_for_its_directories_uses_the_one_another_tree_built_meanwhile() {
    let (f, first, first_path, second, second_path) = paired_program_trees_in(true, true);
    write_tool(&first_path, "first");
    let ahead = gate(&f, &first);
    f.launcher.wait_for(|s| s.active == 1);
    let (manager, tree) = (Arc::clone(&f.manager), second.clone());
    let lint = thread::spawn(move || manager.ensure(&tree, "lint", &[]));
    f.launcher.wait_for(|s| s.active == 2);
    let behind = gate(&f, &second);
    until_waiting(&f.manager, (0, 1));

    f.launcher.release_one();
    assert!(matches!(ahead.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(behind.join().unwrap(), BuildResult::Current);
    assert_eq!(
        f.launcher.with(|s| s.active),
        1,
        "the other build still runs"
    );
    assert_eq!(tool_contents_for_check(&second_path), "first");

    f.launcher.release_one();
    assert!(matches!(lint.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(f.launched_builds(), 2);
}

/// The tree that built the wanted programs has since failed to build others, so it holds none of
/// its own. An agent's request still runs Cargo, and so does one for programs whose inputs changed
/// during their build.
#[test]
fn a_landing_takes_an_earlier_verified_snapshot_from_another_tree() {
    let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
    for (class, verified, shared) in [
        (Class::Land, true, true),
        (Class::Agent, true, false),
        (Class::Land, false, false),
    ] {
        let (f, first, first_path, second, second_path) = paired_program_trees(true);
        let work = crate::steps::Work {
            class: Some(class),
            ..crate::steps::Work::default()
        };
        let activity = steps.begin(crate::steps::Kind::Verb("land".to_owned()), work);
        let _entered = activity.enter();
        f.set_program_input('3');
        write_tool(&first_path, "wanted");
        f.manager.ensure(&first, "programs", &[]);
        if !verified {
            let all = programs::directory(&first_path).join("programs");
            let name = fs::read_to_string(all.join("latest")).unwrap();
            fs::remove_file(all.join(name).join("verified")).unwrap();
        }
        f.launcher.with(|s| s.failing = Some((Some(101), false)));
        f.set_program_input('4');
        let failed = f.manager.ensure(&first, "programs", &[]);
        assert!(matches!(failed, BuildResult::Failed { .. }));
        f.launcher.with(|s| s.failing = None);

        f.set_program_input('3');
        write_tool(&second_path, "built here");
        let result = f.manager.ensure(&second, "programs", &[]);

        assert_eq!(matches!(result, BuildResult::Current), shared, "{class:?}");
        let ran = tool_contents_for_check(&second_path);
        assert_eq!(ran, if shared { "wanted" } else { "built here" });
        assert_eq!(f.launched_builds(), if shared { 2 } else { 3 });
    }
}

pub(crate) fn paired_program_trees(share: bool) -> (Fixture, TreeId, PathBuf, TreeId, PathBuf) {
    paired_program_trees_in(share, false)
}

/// With `gated`, each build runs until the test releases it.
fn paired_program_trees_in(
    share: bool,
    gated: bool,
) -> (Fixture, TreeId, PathBuf, TreeId, PathBuf) {
    let original = fixture(&format!("paired-program-trees-{share}-{gated}"), gated);
    let first = tree();
    let second = TreeId::new("tree-02").unwrap();
    let first_path = original.dir.join("first");
    let second_path = original.dir.join("second");
    fs::create_dir_all(&second_path).unwrap();
    let fixture = manager_in_trees(
        first.clone(),
        first_path.clone(),
        original.git,
        gated,
        Some((second.clone(), second_path.clone())),
        if share {
            ProgramScope::Machine
        } else {
            ProgramScope::Tree
        },
    );
    // Landings compare failures and gate their later passes in landing trees.
    lock(&fixture.landing).extend([first.clone(), second.clone()]);
    (fixture, first, first_path, second, second_path)
}

/// A landing's first pass gated in one tree and then built the base there to compare a failure.
/// Its next pass took another tree and built the unchanged programs a second time.
#[test]
fn a_landing_reuses_the_programs_its_last_pass_built_in_another_tree() {
    let steps = Steps::new(Arc::new(ignite_core::time::SystemClock));
    let land = steps.begin(
        Kind::Loop("landing".to_owned()),
        Work {
            class: Some(Class::Land),
            ..Work::default()
        },
    );
    for (case, share, landing_tree, shared) in [
        ("landing tree", true, true, true),
        ("a ticket's tree", true, false, false),
        ("programs of one tree", false, true, false),
    ] {
        let (f, first, first_path, second, second_path) = paired_program_trees(share);
        if !landing_tree {
            lock(&f.landing).clear();
        }
        let build = |tree: &TreeId, path: &Path, text: &str| {
            write_tool(path, text);
            let before = f.launched_builds();
            f.manager.ensure(tree, "programs", &[]);
            (f.launched_builds() - before, tool_contents_for_check(path))
        };
        let _land = land.enter();
        for (version, text) in [('2', "change"), ('3', "base")] {
            f.git.set_object("a", oid(version));
            assert_eq!(build(&first, &first_path, text), (1, text.into()));
        }
        f.git.set_object("a", oid('2'));
        let expected = if shared { (0, "change") } else { (1, "again") };
        let (builds, text) = build(&second, &second_path, "again");
        assert_eq!((builds, text.as_str()), expected, "{case}");
        // The program's own source, a dependency and a manifest, which selects features.
        for edited in ["b", "a", "Cargo.toml"] {
            f.git.set_object(edited, oid('4'));
            assert_eq!(
                build(&second, &second_path, edited),
                (1, edited.into()),
                "{case}"
            );
        }
    }
}
