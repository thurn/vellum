//! A cloud checkout deletes the outputs of products that a build is not made beside before the
//! incremental caches that the next build of the same crates needs.

use super::*;

/// A volume with 5 GB free, plus 6 GB for each of the build pack's directories that is gone.
struct PackScratch(PathBuf);

impl DiskRoom for PackScratch {
    fn available(&self, _: &Path) -> Option<u64> {
        let gone = PACK.iter().filter(|dir| !self.0.join(dir).exists()).count();
        Some((5 + 6 * gone as u64) * GB)
    }

    fn pause(&self, _: std::time::Duration) {
        panic!("there is no other build that can free space");
    }
}

const PACK: [&str; 2] = ["pack/clippy", "pack/target"];

struct Short {
    trees: crate::trees::tests::Fixture,
    lease: crate::trees::TreeLease,
    cache: PathBuf,
}

/// A checkout on a short disk with a build pack's two directories and the incremental cache of
/// the crate that the ticket changes.
fn short_checkout() -> Short {
    let trees = crate::trees::tests::Fixture::checkout_only_with_headroom(1, 10 * GB);
    let lease = trees.lease("T.1", false);
    let write = |file: &str| {
        let file = lease.path.join(file);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, [1; 64]).unwrap();
        file
    };
    for dir in PACK {
        write(&format!("{dir}/debug/.fingerprint/unit/lib-unit"));
    }
    write("target/debug/.fingerprint/changed/lib-changed");
    let cache = write("target/debug/incremental/changed/s-session/query-cache.bin");
    let outputs = PACK.iter().chain(&["target"]).map(|dir| (*dir).to_owned());
    let compiled = &trees.trees.config().compiled_outputs;
    compiled.set(outputs.collect());
    Short {
        trees,
        lease,
        cache,
    }
}

impl Short {
    fn build(&self, discard_first: &[&str]) {
        let git = fixture("cloud-discard-inputs", false).git;
        let f = manager_in_tree(self.lease.tree.clone(), self.lease.path.clone(), git, false);
        let manager = Arc::try_unwrap(f.manager).ok().unwrap();
        manager.attach_trees(&self.trees.trees);
        let listed = discard_first.iter().map(|dir| (*dir).to_owned()).collect();
        let manager = manager
            .with_room(Arc::new(PackScratch(self.lease.path.clone())))
            .with_discard_first(BTreeMap::from([("tests".to_owned(), listed)]));
        let result = manager.ensure(&self.lease.tree, "tests", &[]);
        assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    }

    fn holds(&self, dir: &str) -> bool {
        self.lease.path.join(dir).exists()
    }
}

#[test]
fn a_short_build_discards_unneeded_outputs_and_keeps_its_incremental_cache() {
    let short = short_checkout();
    short.build(&PACK);
    assert!(short.cache.is_file());
    // The first directory listed made enough room, so the other stays.
    assert!(!short.holds(PACK[0]) && short.holds(PACK[1]));
}

#[test]
fn a_short_build_without_a_list_deletes_its_incremental_cache() {
    let short = short_checkout();
    short.build(&[]);
    assert!(!short.cache.exists());
}

#[test]
fn a_short_build_passes_over_outputs_that_a_command_uses_and_its_own() {
    let short = short_checkout();
    let used = [PACK[0].to_owned()];
    let reader = super::super::output_locks::hold_outputs(
        &short.lease.path,
        &used,
        &crate::build::Use::Read,
    );
    // Another check that runs in the checkout does not keep the unused directories.
    let check = crate::trees::command_lock(&short.lease.path).unwrap();
    check.lock_shared().unwrap();
    short.build(&["target", PACK[0], PACK[1]]);
    assert!(short.cache.is_file());
    assert!(short.holds(PACK[0]) && !short.holds(PACK[1]));
    drop(reader);
}

/// Above half headroom, the known build growth can still require reclaiming a cache.
#[test]
fn a_landing_reclaims_an_idle_target_before_waiting_on_an_unrelated_check() {
    struct Room(PathBuf);

    impl DiskRoom for Room {
        fn available(&self, _: &Path) -> Option<u64> {
            Some(if self.0.join(PACK[1]).exists() {
                6 * GB
            } else {
                12 * GB
            })
        }

        fn pause(&self, _: std::time::Duration) {
            panic!("an idle target supplies room without waiting for the check");
        }
    }

    let short = short_checkout();
    let git = fixture("cloud-reclaim-growth", false).git;
    let f = manager_in_tree(
        short.lease.tree.clone(),
        short.lease.path.clone(),
        git,
        false,
    );
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    manager.attach_trees(&short.trees.trees);
    // The test product starts cold, so its previous cold builds measure the needed growth.
    fs::remove_dir_all(short.lease.path.join("target")).unwrap();
    let manager = manager
        .with_room(Arc::new(Room(short.lease.path.clone())))
        .with_room_outputs(BTreeMap::from([("tests".to_owned(), names(&PACK))]));
    manager.seed_growth("tests", &[8 * GB, 8 * GB]);

    let command = crate::trees::command_lock(&short.lease.path).unwrap();
    command.lock_shared().unwrap();
    let _reader = hold_outputs(&short.lease.path, &names(&[PACK[0]]), &Use::Read).unwrap();
    let result = manager.ensure(&short.lease.tree, "tests", &[]);
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert!(short.holds(PACK[0]));
    assert!(!short.holds(PACK[1]));
}

/// Deleting one product's outputs forgets every build of the tree, though the copied programs
/// are still there. An agent's request still runs Cargo, and so does a landing's for programs
/// whose inputs changed during their build.
#[test]
fn a_landing_keeps_its_programs_when_a_cleanup_forgets_the_trees_builds() {
    use crate::build::programs;
    use crate::build::tests::programs_tests::{tool_contents_for_check, write_tool};
    use crate::steps::{Kind, Steps, Work};

    let steps = Steps::new(Arc::new(ignite_core::time::SystemClock));
    for (class, verified, kept) in [
        (Class::Land, true, true),
        (Class::Agent, true, false),
        (Class::Land, false, false),
    ] {
        let work = Work {
            class: Some(class),
            ..Work::default()
        };
        let activity = steps.begin(Kind::Verb("land".to_owned()), work);
        let _entered = activity.enter();
        let f = fixture(
            &format!("discard-keeps-programs-{class:?}-{verified}"),
            false,
        );
        let build = |live: &str| {
            write_tool(&f.dir, live);
            let before = f.launched_builds();
            f.manager.ensure(&tree(), "programs", &[]);
            (
                f.launched_builds() - before,
                tool_contents_for_check(&f.dir),
            )
        };
        assert_eq!(build("first"), (1, "first".into()));
        if !verified {
            let all = programs::directory(&f.dir).join("programs");
            let name = fs::read_to_string(all.join("latest")).unwrap();
            fs::remove_file(all.join(name).join("verified")).unwrap();
        }
        f.manager.forget(&tree());
        let expected = if kept { (0, "first") } else { (1, "again") };
        let (builds, ran) = build("again");
        assert_eq!((builds, ran.as_str()), expected, "{class:?} {verified}");

        f.manager.forget(&tree());
        f.set_program_input('4');
        assert_eq!(build("edited"), (1, "edited".into()), "{class:?}");
    }
}
