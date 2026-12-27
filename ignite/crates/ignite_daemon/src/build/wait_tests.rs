//! Build wait status and cancellation with builds held open by the test launcher.

use ignite_core::fakes::FakeClock;
use ignite_core::ids::{Handle, SessionId};
use ignite_core::time::Timestamp;

use super::*;
use crate::steps::{Kind, Steps, Work};

#[test]
fn a_private_target_runs_beside_an_artifact_profile_while_shared_units_serialize() {
    let f = fixture("artifact-profile", true);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    manifest.products.get_mut("tests").unwrap().outputs = names(&["units", "app/out/debug"]);
    manifest.products.get_mut("lint").unwrap().outputs = names(&["app/out/lint"]);
    manifest.products.get_mut("fixed").unwrap().outputs = names(&["units", "lib/out/debug"]);
    f.manager.settings.manifest.set(manifest);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let check = || steps.begin(Kind::Verb("check".to_owned()), Work::default());
    let ensure = |work: &Arc<crate::steps::Activity>, product| {
        let (manager, work) = (f.manager.clone(), work.clone());
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), product, &[])
        })
    };

    let first = ensure(&check(), "tests");
    f.launcher.wait_for(|s| s.active == 1);
    let shared = check();
    let progress = shared.subscribe();
    let queued = ensure(&shared, "fixed");
    while !progress.recv().unwrap().starts_with("waiting for ") {}
    let private = check();
    let concurrent = ensure(&private, "lint");
    f.launcher.wait_for(|s| s.active == 2);
    assert_eq!(f.launcher.builds()[1][1], "clippy");
    assert!(private.build_wait().is_none());
    clock.advance(12.0);
    f.launcher.release_one();
    f.launcher.wait_for(|s| s.builds == 3);
    f.launcher.release_one();
    f.launcher.release_one();
    for build in [first, concurrent, queued] {
        assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    }
    assert_eq!(private.waited_for("build-outputs"), None);
    assert_eq!(shared.waited_for("build-outputs"), Some(12.0));
}

#[test]
fn a_queued_build_reports_the_holder_and_keeps_the_wait_age_when_it_changes() {
    let f = fixture("wait-holder", true);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    manifest.products.get_mut("fixed").unwrap().outputs = names(&["other-target"]);
    // A nested output can be deleted by its parent build.
    manifest.products.get_mut("lint").unwrap().outputs = names(&["target", "other-target/lints"]);
    f.manager.settings.manifest.set(manifest);
    let clock = Arc::new(FakeClock::new(Timestamp::from_millis(0)));
    let steps = Steps::new(clock.clone());

    let first = {
        let work = steps.begin(Kind::Verb("check".to_owned()), Work::default());
        work.attach_handle(&Handle::new("C-1").unwrap());
        let manager = f.manager.clone();
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), "fixed", &[])
        })
    };
    f.launcher.wait_for(|s| s.active == 1);
    let second = {
        let work = steps.begin(
            Kind::Loop("ignite-lease-prebuild".to_owned()),
            Work::default(),
        );
        let manager = f.manager.clone();
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    f.launcher.wait_for(|s| s.active == 2);

    let gate = steps.begin(Kind::Verb("check".to_owned()), Work::default());
    let progress = gate.subscribe();
    let queued = {
        let (manager, gate) = (f.manager.clone(), gate.clone());
        thread::spawn(move || {
            let _entered = gate.enter();
            manager.ensure(&tree(), "lint", &[])
        })
    };
    let next_wait = || loop {
        let line = progress.recv().unwrap();
        if line.starts_with("waiting for ") {
            break line;
        }
    };
    assert_eq!(
        next_wait(),
        "waiting for the build of fixed in tree-01 (ignite check C-1) to finish before building lint"
    );
    assert_eq!(gate.build_wait().unwrap().1, clock.now());
    clock.advance(180.0);
    f.launcher.release_one();
    assert!(matches!(first.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(
        next_wait(),
        "waiting for the build of tests in tree-01 (ignite-lease-prebuild) to finish before building lint"
    );
    let view = gate.view();
    assert_eq!(view.waiting_s, Some(180.0));
    assert_eq!(gate.build_wait().unwrap().1, clock.now());
    assert!(view.doing().contains("ignite-lease-prebuild"));
    assert_eq!(f.launcher.builds().len(), 2);

    clock.advance(12.0);
    f.launcher.release_one();
    assert!(matches!(second.join().unwrap(), BuildResult::Built { .. }));
    f.launcher.wait_for(|s| s.builds == 3);
    f.launcher.release_one();
    assert!(matches!(queued.join().unwrap(), BuildResult::Built { .. }));
    assert!(gate.view().waiting_for.is_none());
    assert!(gate.build_wait().is_none());
    assert_eq!(gate.waited_for("build-outputs"), Some(180.0));
    assert_eq!(gate.waited_for("lease-build"), Some(12.0));
    let details = gate.test_snapshot().details;
    assert!(details["build-outputs"].contains("ignite check C-1"));
    assert!(details["lease-build"].contains("before building lint"));
}

#[test]
fn joined_and_queued_requests_follow_build_output_until_the_owner_disappears() {
    let f = fixture("wait-progress", true);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let check = || steps.begin(Kind::Verb("check".to_owned()), Work::default());
    let owner = check();
    owner.attach_handle(&Handle::new("C-1").unwrap());
    let ensure = |work: &Arc<crate::steps::Activity>, product| {
        let (manager, work) = (f.manager.clone(), work.clone());
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), product, &[])
        })
    };
    let building = ensure(&owner, "tests");
    f.launcher.wait_for(|s| s.active == 1);
    let wait = |work: &Arc<crate::steps::Activity>, product| {
        let progress = work.subscribe();
        let thread = ensure(work, product);
        while !progress.recv().unwrap().starts_with("waiting for ") {}
        thread
    };
    let joined = check();
    let joining = wait(&joined, "tests");
    let queued = check();
    let queuing = wait(&queued, "lint");
    let assert_progress_at = |at| {
        for waiter in [&joined, &queued] {
            let (what, when) = waiter.build_wait().unwrap();
            assert!(
                what.contains("the build of tests in tree-01 (ignite check C-1)"),
                "{what}"
            );
            assert_eq!(when, at);
        }
    };
    assert_progress_at(clock.now());

    clock.advance(1_000.0);
    let output = f.dir.join("live-output.log");
    fs::write(&output, "Compiling test helpers").unwrap();
    assert_progress_at(clock.now());

    clock.advance(1_000.0);
    let units = f.launcher.with(|s| {
        s.runs
            .last()
            .unwrap()
            .env
            .iter()
            .find(|(key, _)| key == UNITS_ENV)
            .unwrap()
            .1
            .clone()
    });
    fs::write(units, "a finished compiler unit").unwrap();
    let last = clock.now();
    assert_progress_at(last);

    // The verb process can end or keep mirroring its outer step while a daemon thread
    // still holds the output directories. Neither should refresh the build's stall age.
    owner.finish();
    clock.advance(1_000.0);
    queued.report(Some("new check step"), &[], None, None);
    fs::write(output, "Compiling test helpers after owner exit").unwrap();
    assert_progress_at(last);
    assert_eq!(queued.view().waiting_s, Some(3_000.0));

    queued.request_stop().unwrap();
    assert!(matches!(
        queuing.join().unwrap(),
        BuildResult::Failed { .. }
    ));
    f.launcher.release_one();
    assert!(matches!(
        building.join().unwrap(),
        BuildResult::Built { .. }
    ));
    assert_eq!(joining.join().unwrap(), BuildResult::Current);
    assert_eq!(f.launcher.builds().len(), 1);
    assert_eq!(joined.waited_for("shared-build"), Some(3_000.0));
    assert_eq!(joined.waited_for("build-outputs"), None);
    assert_eq!(queued.waited_for("build-outputs"), Some(3_000.0));
    assert_eq!(queued.waited_for("shared-build"), None);
}

/// A command stopped while its build waited, joined to another command's build of the same
/// state or for another build writing the same outputs, went on waiting until that build ended.
/// Both waits now give up once the work that asked is stopped, and the build they waited on runs
/// on.
#[test]
fn a_stopped_request_stops_waiting_for_another_build() {
    let f = fixture("stopped-wait", true);
    let first = {
        let manager = Arc::clone(&f.manager);
        thread::spawn(move || manager.ensure(&tree(), "tests", &[]))
    };
    f.launcher.wait_for(|s| s.active == 1);
    let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
    for (product, waiting) in [("tests", (1, 0)), ("lint", (0, 1))] {
        let check = steps.begin(
            crate::steps::Kind::Verb("check".to_owned()),
            crate::steps::Work::default(),
        );
        let waiter = {
            let (manager, check) = (Arc::clone(&f.manager), Arc::clone(&check));
            thread::spawn(move || {
                let _entered = check.enter();
                manager.ensure(&tree(), product, &[])
            })
        };
        until_waiting(&f.manager, waiting);
        check.request_stop().unwrap();
        let result = waiter.join().unwrap();
        let BuildResult::Failed { output, .. } = result else {
            panic!("{product}: {result:?}");
        };
        let text = fs::read_to_string(output).unwrap();
        assert!(text.contains("its work was asked to stop"), "{text}");
        assert_eq!(f.manager.waiting(), (0, 0));
    }
    // The build they waited on is still the only one, and finishes as before.
    assert_eq!(f.launcher.with(|s| s.active), 1);
    f.launcher.release_one();
    assert!(matches!(first.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(f.launcher.builds().len(), 1);
}

/// While the tree's lease copies another tree's build into it, a build waits for the copy and
/// says so, and starts once the copy is done: the copy deletes and replaces the target
/// directories the build would write.
#[test]
fn a_build_waits_while_its_tree_is_seeded_and_says_so() {
    let f = fixture("seeding", false);
    let seeding = crate::trees::Seeding::start(f.dir.clone(), tree());
    let steps = crate::steps::Steps::new(Arc::new(ignite_core::time::SystemClock));
    let work = steps.begin(
        crate::steps::Kind::Verb("test".to_owned()),
        crate::steps::Work::default(),
    );
    let waiter = {
        let (manager, work) = (Arc::clone(&f.manager), Arc::clone(&work));
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    while work.waits().is_empty() {
        assert!(!waiter.is_finished(), "{:?}", waiter.join());
        thread::yield_now();
    }
    assert_eq!(work.waits(), ["tree-01's build directories to be copied"]);
    assert!(f.launcher.builds().is_empty());

    drop(seeding);

    let result = waiter.join().unwrap();
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    assert_eq!(f.launcher.builds().len(), 1);
}

/// A fresh lease builds every prebuild product in turn, and a command in the tree that needed
/// another product waited for each of them. The lease's build is a guess, so a command that
/// asks for a product now stops it, and builds once the build already running ends.
#[test]
fn a_lease_build_gives_way_to_a_command_that_asks_for_another_product() {
    let f = fixture("prebuild-yields", true);
    let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::from_millis(0))));
    let lease = steps.begin(
        Kind::Loop("ignite-lease-prebuild".to_owned()),
        Work::default(),
    );
    let guessed = {
        let (manager, lease) = (f.manager.clone(), lease.clone());
        thread::spawn(move || {
            let _entered = lease.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    f.launcher.wait_for(|s| s.active == 1);
    assert!(!lease.stop_requested());

    let gate = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let progress = gate.subscribe();
    let asked = {
        let (manager, gate) = (f.manager.clone(), gate.clone());
        thread::spawn(move || {
            let _entered = gate.enter();
            manager.ensure(&tree(), "lint", &[])
        })
    };
    while !progress.recv().unwrap().starts_with("waiting for ") {}
    assert!(lease.stop_requested());

    f.launcher.release_one();
    let _ = guessed.join().unwrap();
    f.launcher.wait_for(|s| s.active == 1);
    f.launcher.release_one();
    assert!(matches!(asked.join().unwrap(), BuildResult::Built { .. }));
}

#[path = "landing_wait_tests.rs"]
mod landing_wait_tests;

/// One lease build waiting on another does not stop it: neither knows what the holder needs.
#[test]
fn a_lease_build_does_not_stop_another_guess() {
    let f = fixture("prebuild-no-yield", true);
    let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::from_millis(0))));
    let first = steps.begin(
        Kind::Loop("ignite-idle-prebuild".to_owned()),
        Work::default(),
    );
    let running = {
        let (manager, first) = (f.manager.clone(), first.clone());
        thread::spawn(move || {
            let _entered = first.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    f.launcher.wait_for(|s| s.active == 1);
    let second = steps.begin(
        Kind::Loop("ignite-lease-prebuild".to_owned()),
        Work::default(),
    );
    let progress = second.subscribe();
    let queued = {
        let (manager, second) = (f.manager.clone(), second.clone());
        thread::spawn(move || {
            let _entered = second.enter();
            manager.ensure(&tree(), "lint", &[])
        })
    };
    while !progress.recv().unwrap().starts_with("waiting for ") {}
    assert!(!first.stop_requested());
    f.launcher.release_one();
    assert!(matches!(running.join().unwrap(), BuildResult::Built { .. }));
    f.launcher.wait_for(|s| s.active == 1);
    f.launcher.release_one();
    assert!(matches!(queued.join().unwrap(), BuildResult::Built { .. }));
}

/// The build of a client waited for a check that read the client's programs, and kept the
/// directory of compiled crates it shares with the engine's tests, so their build waited too
/// although nothing read what it writes. Now that build goes first, and the client's follows it.
#[test]
fn a_build_that_waits_for_readers_leaves_its_other_directories_to_builds() {
    let f = fixture("reader-aside", true);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    for (product, own) in [
        ("tests", "app/out"),
        ("fixed", "lib/out"),
        ("lint", "app/out"),
    ] {
        manifest.products.get_mut(product).unwrap().outputs = names(&["units", own]);
    }
    f.manager.settings.manifest.set(manifest);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let check = || steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let ensure = |work: &Arc<crate::steps::Activity>, product| {
        let (manager, work) = (f.manager.clone(), work.clone());
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), product, &[])
        })
    };
    let until_said = |work: &Arc<crate::steps::Activity>, part: &str| {
        while !work.waits().iter().any(|wait| wait.contains(part)) {
            thread::yield_now();
        }
    };

    let reader = hold_outputs(&f.dir, &names(&["app/out"]), &Use::Read).unwrap();
    let (client, engine, also_read) = (check(), check(), check());
    let waiting = ensure(&client, "tests");
    until_said(&client, "published products in use");

    // This one replaces what the reader reads, so it cannot start and does not go first.
    let blocked = ensure(&also_read, "lint");
    until_waiting(&f.manager, (0, 1));
    assert!(f.launcher.builds().is_empty());

    let first = ensure(&engine, "fixed");
    f.launcher.wait_for(|s| s.active == 1);
    assert_eq!(engine.waited_for("build-outputs"), None);

    // With the reader gone, the client's build still waits for the one that went first.
    until_said(&client, "the build of fixed in tree-01");
    drop(reader);
    clock.advance(12.0);
    assert_eq!(f.launcher.builds().len(), 1);
    f.launcher.release_one();
    assert!(matches!(first.join().unwrap(), BuildResult::Built { .. }));

    for builds in [2, 3] {
        f.launcher.wait_for(|s| s.builds == builds);
        assert_eq!(f.launcher.with(|s| s.active), 1);
        f.launcher.release_one();
    }
    for build in [waiting, blocked] {
        assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    }
    assert_eq!(client.waited_for("build-outputs"), Some(12.0));
}

/// A build that waits for readers holds no room on the volume, and one that went first does not
/// wait for it to free any: each would otherwise wait for the other.
#[test]
fn a_build_that_stands_aside_reserves_nothing() {
    let f = fixture("reader-aside-room", true);
    let outputs = names(&["target"]);
    let reader = hold_outputs(&f.dir, &outputs, &Use::Read).unwrap();
    let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
    let work = steps.begin(Kind::Verb("check".to_owned()), Work::default());
    let build = {
        let (manager, work) = (f.manager.clone(), work.clone());
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    while work.waits().is_empty() {
        thread::yield_now();
    }
    {
        let state = lock(&f.manager.state);
        assert!(state.flights.values().all(|flight| flight.stands_aside()));
        assert!(!state.others_running(None));
        assert!(state.reservations.is_empty());
    }
    drop(reader);
    f.launcher.wait_for(|s| s.active == 1);
    assert!(lock(&f.manager.state).others_running(None));
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
}

#[path = "holder_tests.rs"]
mod holder_tests;

/// Two families of one landing read the same program. The first fell back to the
/// live file. Once it finishes, even a whole-tree writer can run beside the copy.
#[test]
fn a_writer_waits_only_for_the_live_reader_and_records_its_family() {
    let f = fixture("live-and-copy", false);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let work = Work {
        session: Some(SessionId::new("s-1").unwrap()),
        ..Work::default()
    };
    let land = steps.begin(Kind::Verb("land".into()), work);
    land.attach_handle(&Handle::new("L-1").unwrap());
    let _entered = land.enter();
    let tool = format!("target/tool{}", std::env::consts::EXE_SUFFIX);
    fs::create_dir_all(f.dir.join("target")).unwrap();
    fs::write(f.dir.join(&tool), "first").unwrap();
    let hash = "ab".repeat(32).parse().unwrap();
    programs::publish(&f.dir, "copy", &hash, &names(&["target/tool"]), true).unwrap();
    let _copy = crate::checks::program_reader(&f.dir, "copy");
    let live = crate::checks::program_reader(&f.dir, "live");
    let raw = product_lock(&f.dir).unwrap();
    assert!(matches!(
        raw.try_lock(),
        Err(std::fs::TryLockError::WouldBlock)
    ));

    let writer = {
        let (manager, land) = (f.manager.clone(), land.clone());
        thread::spawn(move || {
            let _entered = land.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    while land.waits().is_empty() {
        assert!(!writer.is_finished());
        thread::yield_now();
    }
    assert!(f.launcher.builds().is_empty());
    assert_eq!(
        land.waits(),
        ["published products in use in tree-01 held by land L-1 (live)"]
    );
    clock.advance(30.0);
    drop(live);
    assert!(matches!(writer.join().unwrap(), BuildResult::Built { .. }));
    raw.try_lock().unwrap();
    fs::remove_file(f.dir.join(&tool)).unwrap();
    let (_, paths) = programs::variable().unwrap();
    let copy = std::env::split_paths(&paths).next().unwrap();
    assert_eq!(fs::read_to_string(copy.join(tool)).unwrap(), "first");
    assert_eq!(
        land.test_snapshot().details["outputs-in-use"],
        "30 s: tests waited for land L-1 (live)"
    );
}

/// A gate that is refused has no more use for the builds its listing waits for. Such a build
/// ends, unless another command waits for it.
#[test]
fn a_build_its_gate_leaves_ends_unless_another_command_waits_for_it() {
    let f = fixture("left-build", true);
    f.launcher.state.lock().unwrap().ends_unwanted = true;
    let build = |left: &crate::steps::leave::Leave| {
        let (manager, left) = (Arc::clone(&f.manager), Arc::clone(left));
        thread::spawn(move || {
            let _left = crate::steps::leave::enter(&[left]);
            manager.ensure(&tree(), "tests", &[])
        })
    };
    let raise = |left: &crate::steps::leave::Leave| {
        left.store(true, std::sync::atomic::Ordering::SeqCst);
    };

    let alone = crate::steps::leave::Leave::default();
    let gate = build(&alone);
    f.launcher.wait_for(|s| s.active == 1);
    raise(&alone);
    assert!(matches!(gate.join().unwrap(), BuildResult::Failed { .. }));
    assert_eq!(f.launcher.with(|s| (s.active, s.ended)), (0, 1));

    // The build that was ended is not remembered as a failure, so the next one builds.
    let (first, second) = (
        crate::steps::leave::Leave::default(),
        crate::steps::leave::Leave::default(),
    );
    let gate = build(&first);
    f.launcher.wait_for(|s| s.active == 1);
    let other = build(&second);
    until_waiting(&f.manager, (1, 0));
    raise(&first);
    let looks = f.launcher.with(|s| s.wanted);
    f.launcher.wait_for(|s| s.wanted > looks + 1);
    f.launcher.release_one();
    f.launcher.release_one();
    assert!(matches!(gate.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(other.join().unwrap(), BuildResult::Current);
    assert_eq!(f.launcher.with(|s| (s.builds, s.ended)), (2, 1));
}

/// A request that joined a build too late to keep it going builds for itself.
#[test]
fn a_request_that_joined_an_ended_build_builds_again() {
    use crate::steps::leave::Kept as _;
    let f = fixture("ended-build", true);
    f.launcher.state.lock().unwrap().ends_unwanted = true;
    let steps = Steps::new(Arc::new(ignite_core::time::SystemClock));
    let gate = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let owner = {
        let (manager, gate) = (Arc::clone(&f.manager), Arc::clone(&gate));
        thread::spawn(move || {
            let _entered = gate.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    f.launcher.wait_for(|s| s.active == 1);
    // The build was given up just before the other request joined it.
    let flight = lock(&f.manager.state).flights.values().next().cloned();
    assert!(!flight.unwrap().kept(false));
    let manager = Arc::clone(&f.manager);
    let joined = thread::spawn(move || manager.ensure(&tree(), "tests", &[]));
    until_waiting(&f.manager, (1, 0));
    gate.finish();
    f.launcher.wait_for(|s| s.ended == 1 && s.active == 1);
    f.launcher.release_one();
    f.launcher.release_one();
    assert!(matches!(owner.join().unwrap(), BuildResult::Failed { .. }));
    assert!(matches!(joined.join().unwrap(), BuildResult::Built { .. }));
}

/// A waiter whose inputs match a running build reuses the completed output without rebuilding.
/// A waiter for the same product with changed inputs builds separately instead of joining it.
#[test]
fn matching_waiter_reuses_output_while_incompatible_inputs_build_separately() {
    let f = fixture("shared-vs-incompatible", true);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let check = || steps.begin(Kind::Verb("land".to_owned()), Work::default());
    let ensure = |work: &Arc<crate::steps::Activity>| {
        let (manager, work) = (f.manager.clone(), work.clone());
        thread::spawn(move || {
            let _entered = work.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };

    let owner = steps.begin(Kind::Verb("test".into()), Work::default());
    owner.attach_handle(&Handle::new("T-1").unwrap());
    let building = ensure(&owner);
    f.launcher.wait_for(|s| s.active == 1);

    let matching = check();
    let matching_wait = ensure(&matching);
    until_waiting(&f.manager, (1, 0));

    // Change an input object so the next request has a different hash and cannot join.
    f.git.set_object("a", oid('2'));
    let incompatible = check();
    let incompatible_wait = ensure(&incompatible);
    until_waiting(&f.manager, (1, 1));

    clock.advance(10.0);
    f.launcher.release_one();
    assert!(matches!(
        building.join().unwrap(),
        BuildResult::Built { .. }
    ));
    assert_eq!(matching_wait.join().unwrap(), BuildResult::Current);
    assert_eq!(matching.waited_for("shared-build"), Some(10.0));
    assert_eq!(matching.waited_for("build-outputs"), None);
    // Only the test receives the build cost. The landing records whose work it joined.
    let finished = matching.test_snapshot();
    let shared = &finished.intervals["shared-build"];
    assert_eq!(shared.len(), 1);
    assert_eq!(shared[0].at, Timestamp::EPOCH.plus_seconds(10.0));
    assert_eq!(
        shared[0].what,
        "the build of tests in tree-01 (ignite test T-1)"
    );

    f.launcher.wait_for(|s| s.builds == 2);
    clock.advance(5.0);
    f.launcher.release_one();
    assert!(matches!(
        incompatible_wait.join().unwrap(),
        BuildResult::Built { .. }
    ));
    assert_eq!(incompatible.waited_for("build-outputs"), Some(10.0));
    assert_eq!(incompatible.waited_for("shared-build"), None);
    assert_eq!(f.launcher.builds().len(), 2);
}

/// If the owner of a flight drops its guard without finishing (as on a panic), any joined waiter
/// is released promptly with a failure, the flight is cleared, and the next request builds fresh.
#[test]
fn a_vanished_owner_releases_a_joined_waiter() {
    let f = fixture("vanished-owner", false);
    let plan = f.manager.plan(&tree(), "tests", &[]).unwrap();
    let flight = Arc::new(Flight::new(
        plan.product.outputs.clone(),
        Some("gone-owner".to_owned()),
        None,
    ));
    lock(&f.manager.state).flights.insert(
        (plan.request.clone(), plan.hash.clone()),
        Arc::clone(&flight),
    );
    let guard = flight::FlightGuard::new(&f.manager, plan.request, plan.hash, flight);

    let manager = Arc::clone(&f.manager);
    let waiter = thread::spawn(move || manager.ensure(&tree(), "tests", &[]));
    until_waiting(&f.manager, (1, 0));

    drop(guard);

    let result = waiter.join().unwrap();
    let BuildResult::Failed { output, .. } = result else {
        panic!("expected failure when owner vanishes, got {result:?}");
    };
    let text = fs::read_to_string(output).unwrap();
    assert!(
        text.contains("the build stopped without a result"),
        "{text}"
    );
    {
        let state = lock(&f.manager.state);
        assert!(state.flights.is_empty());
        assert!(state.reservations.is_empty());
    }
    assert!(matches!(
        f.manager.ensure(&tree(), "tests", &[]),
        BuildResult::Built { .. }
    ));
    assert_eq!(f.launcher.builds().len(), 1);
}

/// A tree whose `test-targets` product builds the test targets of any packages, and whose
/// `platform` product names its packages, as `command` says, in the same directory.
fn named_packages(name: &str, command: &str) -> Fixture {
    let f = fixture(name, true);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    let platform = product(command, &["crate-lib:b"]);
    manifest.products.insert("platform".to_owned(), platform);
    f.manager.settings.manifest.set(manifest);
    f.launcher.with(|s| {
        s.whole_tree.push_str("b v0.1.0 (/t/b)|\n");
        s.subset_tree.clone_from(&s.whole_tree);
    });
    for (file, text) in [("b/Cargo.toml", "[package]"), ("target/tests", "binary")] {
        let path = f.dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    f
}

/// Asks for `platform` while the whole workspace's `test-targets` builds, lets that build end,
/// and returns the answer.
fn platform_after_the_whole_build(f: &Fixture, changed: impl FnOnce()) -> BuildResult {
    let ensure = |product: &'static str| {
        let manager = Arc::clone(&f.manager);
        thread::spawn(move || manager.ensure(&tree(), product, &[]))
    };
    let whole = ensure("test-targets");
    f.launcher.wait_for(|s| s.active == 1);
    changed();
    let platform = ensure("platform");
    until_waiting(&f.manager, (0, 1));
    // Its binaries are half made until the larger build ends, so it gets no answer before then.
    assert!(!platform.is_finished());
    assert!(!f.manager.current(&tree(), "platform", &[]));
    f.launcher.release_one();
    assert!(matches!(whole.join().unwrap(), BuildResult::Built { .. }));
    f.launcher.release_one();
    platform.join().unwrap()
}

/// A landing's `ignite-platform-tests` waited for `ignite-tests`, took the outputs for itself
/// and ran a Cargo that compiled nothing. The finished build answers it now.
#[test]
fn a_test_build_of_named_packages_uses_the_larger_build_it_waited_for() {
    let f = named_packages("named", "cargo test --no-run -p b --lib");
    assert_eq!(
        platform_after_the_whole_build(&f, || {}),
        BuildResult::Current
    );
    // Nor does a later request wait for a command that reads the finished outputs.
    let reader = hold_outputs(&f.dir, &names(&["target"]), &Use::Read).unwrap();
    assert_eq!(
        f.manager.ensure(&tree(), "platform", &[]),
        BuildResult::Current
    );
    drop(reader);
    assert!(f.manager.current(&tree(), "platform", &[]));
    assert_eq!(f.launcher.builds().len(), 1);
    // Damaged outputs answer for nobody.
    crate::build::repair::mark_suspect(&f.dir.join("target"));
    assert!(!f.manager.current(&tree(), "platform", &[]));
}

#[test]
fn a_test_build_the_larger_one_does_not_cover_takes_its_own_turn() {
    let edit = |f: &Fixture, case: &str| match case {
        "features" => f
            .launcher
            .with(|s| s.subset_tree.push_str("serde v1.0.0|\n")),
        "input" => f.git.set_object("a", oid('2')),
        "untested" => fs::write(f.dir.join("b/Cargo.toml"), "[lib]\ntest = false").unwrap(),
        _ => {}
    };
    for (case, command) in [
        ("profile", "cargo test --no-run --release -p b --lib"),
        ("target", "cargo test --no-run --target wasm32 -p b --lib"),
        ("features", "cargo test --no-run -p b --lib"),
        ("input", "cargo test --no-run -p b --lib"),
        ("untested", "cargo test --no-run -p b --lib"),
    ] {
        let f = named_packages(case, command);
        let result = platform_after_the_whole_build(&f, || edit(&f, case));
        assert!(matches!(result, BuildResult::Built { .. }), "{case}");
        assert_eq!(f.launcher.builds().len(), 2, "{case}");
        assert_eq!(f.launcher.with(|s| s.max_active), 1, "{case}");
    }
}

/// In a two-product retest, a build waiting on a running test's own directory stands aside and
/// lets another product that only shares the crates directory build immediately once tests run.
#[test]
fn a_retest_build_waiting_on_shared_outputs_lets_another_product_build() {
    let f = fixture("retest-aside", true);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    for (product, own) in [("tests", "app/out"), ("fixed", "lib/out")] {
        manifest.products.get_mut(product).unwrap().outputs = names(&["units", own]);
    }
    f.manager.settings.manifest.set(manifest);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let test = steps.begin(
        Kind::Verb("test".to_owned()),
        Work {
            session: Some(SessionId::new("s-1").unwrap()),
            ..Work::default()
        },
    );
    test.attach_handle(&Handle::new("T-1").unwrap());
    let rust = {
        let _entered = test.enter();
        crate::checks::cargo_runner(&f.dir, "rust", "app/out", true)
    };
    rust.tests_started();
    let ensure = |product: &'static str| {
        let (manager, test) = (Arc::clone(&f.manager), Arc::clone(&test));
        thread::spawn(move || {
            let _entered = test.enter();
            manager.ensure(&tree(), product, &[])
        })
    };
    let blocked = ensure("tests");
    while test.waits().is_empty() {
        thread::yield_now();
    }
    let unrelated = ensure("fixed");
    f.launcher.wait_for(|s| s.active == 1);
    clock.advance(15.0);
    f.launcher.release_one();
    assert!(matches!(
        unrelated.join().unwrap(),
        BuildResult::Built { .. }
    ));
    drop(rust);
    f.launcher.wait_for(|s| s.builds == 2);
    f.launcher.release_one();
    assert!(matches!(blocked.join().unwrap(), BuildResult::Built { .. }));
    let snapshot = test.test_snapshot();
    assert_eq!(
        snapshot.details["outputs-in-use"],
        "15 s: tests waited for test T-1 (rust)"
    );
}
