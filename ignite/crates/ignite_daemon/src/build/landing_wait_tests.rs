//! Landings can build while a speculative build uses independent outputs.

use super::*;

struct Room;

impl crate::build::DiskRoom for Room {
    fn available(&self, _: &Path) -> Option<u64> {
        Some(200 * ignite_core::capacity::BYTES_PER_GB)
    }

    fn pause(&self, _: std::time::Duration) {
        panic!("both products fit");
    }
}

#[test]
fn a_landing_build_runs_beside_an_unrelated_lease_build() {
    let trees = crate::trees::tests::Fixture::checkout_only(1);
    let lease = trees.lease("T.1", false);
    let git = fixture("prebuild-unrelated", false).git;
    let f = manager_in_tree(lease.tree.clone(), lease.path, git, true);
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    manager.attach_trees(&trees.trees);
    let manager = Arc::new(manager.with_room(Arc::new(Room)));
    let mut manifest = (*manager.settings.manifest.get()).clone();
    manifest.products.get_mut("lint").unwrap().outputs = names(&["other-target"]);
    manager.settings.manifest.set(manifest);
    let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
    let prebuild = steps.begin(
        Kind::Loop("ignite-lease-prebuild".to_owned()),
        Work::default(),
    );
    let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let build = |work: &Arc<crate::steps::Activity>, product| {
        let (manager, work, tree) = (manager.clone(), work.clone(), lease.tree.clone());
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree, product, &[])
        })
    };

    let guessed = build(&prebuild, "tests");
    f.launcher.wait_for(|state| state.active == 1);
    let asked = build(&land, "lint");
    f.launcher.wait_for(|state| state.active == 2);
    assert!(!prebuild.stop_requested());
    assert!(land.waits().is_empty());
    f.launcher.release_one();
    f.launcher.release_one();
    assert!(matches!(asked.join().unwrap(), BuildResult::Built { .. }));
    assert!(matches!(guessed.join().unwrap(), BuildResult::Built { .. }));
}

#[test]
fn a_landing_build_waits_for_its_writer_and_proceeds_when_it_releases_outputs() {
    let trees = crate::trees::tests::Fixture::checkout_only(1);
    let lease = trees.lease("T.1", false);
    let git = fixture("landing-output-release", false).git;
    let mut f = manager_in_tree(lease.tree.clone(), lease.path, git, true);
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    manager.attach_trees(&trees.trees);
    f.manager = Arc::new(manager.with_room(Arc::new(Room)));
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    let outputs = names(&["app/out/debug"]);
    manifest.products.get_mut("tests").unwrap().outputs = outputs.clone();
    f.manager.settings.manifest.set(manifest);

    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let relevant =
        crate::build::hold_outputs(&f.dir, &outputs, &crate::build::Use::Replace).unwrap();
    let unrelated = crate::build::hold_outputs(
        &f.dir,
        &names(&["other/target"]),
        &crate::build::Use::Replace,
    )
    .unwrap();
    let progress = land.subscribe();
    let manager = f.manager.clone();
    let work = land.clone();
    let build = thread::spawn(move || {
        let _entered = work.enter();
        manager.ensure(&lease.tree, "tests", &[])
    });

    while !progress
        .recv()
        .unwrap()
        .starts_with("waiting for published products")
    {}
    assert!(f.launcher.builds().is_empty());
    clock.advance(20.0);
    drop(relevant);
    f.launcher.wait_for(|s| s.active == 1);
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(land.waited_for("outputs-in-use"), Some(20.0));
    assert_eq!(land.waited_for("build-slot"), None);
    drop(unrelated);
}
