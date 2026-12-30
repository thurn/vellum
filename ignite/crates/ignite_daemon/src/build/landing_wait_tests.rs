//! Landings can build while a speculative build uses independent outputs.

use super::holder_tests::{ensure, landing, sharing_units, until_said};
use super::*;
use crate::build::{Use, try_outputs};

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

/// Asks for `platform` while every core is taken, and builds the whole workspace's
/// `test-targets` meanwhile. The cores for `platform` come before that build ends when
/// `cores_first`, and after it otherwise. `changed` runs while that build compiles. Returns the answer for `platform`.
fn platform_passed_by_the_whole_build(
    f: &Fixture,
    cores_first: bool,
    changed: impl FnOnce(),
) -> BuildResult {
    let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
    let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
    f.launcher.with(|s| s.cores_busy = true);
    let platform = {
        let (manager, land) = (Arc::clone(&f.manager), Arc::clone(&land));
        thread::spawn(move || {
            let _entered = land.enter();
            manager.ensure(&tree(), "platform", &[])
        })
    };
    f.launcher.wait_for(|s| s.queued == 1);
    f.launcher.with(|s| s.cores_busy = false);
    let manager = Arc::clone(&f.manager);
    let whole = thread::spawn(move || manager.ensure(&tree(), "test-targets", &[]));
    f.launcher.wait_for(|s| s.active == 1);
    changed();
    if cores_first {
        f.launcher.with(|s| s.granted = 1);
        // The writer still has the outputs, so nothing answers the request before it ends.
        while !land
            .waits()
            .iter()
            .any(|wait| wait.contains("the build of test-targets in tree-01"))
        {
            thread::yield_now();
        }
        assert!(!platform.is_finished());
        assert_eq!(f.launcher.builds().len(), 1);
    }
    f.launcher.release_one();
    assert!(matches!(whole.join().unwrap(), BuildResult::Built { .. }));
    if !cores_first {
        f.launcher.with(|s| s.granted = 1);
    }
    f.launcher.release_one(); // Lets a second build finish and fail the caller's assertion.
    platform.join().unwrap()
}

/// `ignite-platform-tests` waited for cores and lent its outputs to `ignite-tests`, which made
/// the same binaries. It then took the outputs and cores for a Cargo that compiled nothing.
#[test]
fn a_build_that_stood_aside_uses_what_the_build_that_went_first_made() {
    for cores_first in [true, false] {
        let name = format!("passed-{cores_first}");
        let f = named_packages(&name, "cargo test --no-run -p b --lib");
        let result = platform_passed_by_the_whole_build(&f, cores_first, || {});
        assert_eq!(result, BuildResult::Current, "{name}");
        assert_eq!(f.launcher.builds().len(), 1, "{name}");
        assert!(f.manager.current(&tree(), "platform", &[]), "{name}");
        // The outputs are free again for the next writer.
        assert!(
            crate::build::try_outputs(
                &f.dir,
                Some(&names(&["target"])),
                &crate::build::Use::Replace
            )
            .unwrap()
            .is_some(),
            "{name}"
        );
    }
}

/// The build that went first wrote the same directory for another profile, or an edit came
/// while it compiled, so the one that stood aside waits for it and then runs.
#[test]
fn a_build_that_stood_aside_still_runs_after_an_incompatible_writer() {
    for (case, command) in [
        ("profile", "cargo test --no-run --release -p b --lib"),
        ("input", "cargo test --no-run -p b --lib"),
    ] {
        for cores_first in [true, false] {
            let name = format!("passed-{case}-{cores_first}");
            let f = named_packages(&name, command);
            let edit = || {
                if case == "input" {
                    f.git.set_object("b", oid('2'));
                }
            };
            let result = platform_passed_by_the_whole_build(&f, cores_first, edit);
            assert!(matches!(result, BuildResult::Built { .. }), "{name}");
            assert_eq!(f.launcher.builds().len(), 2, "{name}");
            assert_eq!(f.launcher.with(|s| s.max_active), 1, "{name}");
        }
    }
}

/// A landing's `platform` waited for `test-targets`, which made its test programs too. The build
/// of another product then took the shared directory first, and `platform` waited for all of it
/// although nothing was left to compile.
#[test]
fn a_finished_build_answers_its_waiter_while_another_product_builds() {
    for case in ["covered", "profile", "input", "interrupted"] {
        let release = if case == "profile" { "--release " } else { "" };
        let command = format!("cargo test --no-run {release}-p b --lib");
        let f = named_packages(&format!("answers-{case}"), &command);
        let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
        let land = steps.begin(Kind::Verb("land".to_owned()), Work::default());
        let whole = {
            let manager = Arc::clone(&f.manager);
            thread::spawn(move || manager.ensure(&tree(), "test-targets", &[]))
        };
        f.launcher.wait_for(|s| s.active == 1);
        match case {
            "input" => f.git.set_object("b", oid('2')),
            "interrupted" => f.launcher.with(|s| s.failing = Some((None, false))),
            _ => {}
        }
        let platform = {
            let (manager, land) = (Arc::clone(&f.manager), Arc::clone(&land));
            thread::spawn(move || {
                let _entered = land.enter();
                manager.ensure(&tree(), "platform", &[])
            })
        };
        until_waiting(&f.manager, (0, 1));
        // Any waiter can wake first when a build ends. Reserve the outputs for the other product
        // before that, so that it always goes next.
        let plan = f.manager.plan(&tree(), "tests", &[]).unwrap();
        let flight = Arc::new(Flight::new(plan.product.outputs.clone(), None, None));
        let key = (plan.request.clone(), plan.hash.clone());
        let mut state = lock(&f.manager.state);
        state.flights.insert(key, Arc::clone(&flight));
        drop(state);
        let next =
            crate::build::flight::FlightGuard::new(&f.manager, plan.request, plan.hash, flight);
        f.launcher.release_one();
        whole.join().unwrap();
        f.launcher.with(|s| s.failing = None);
        if case == "covered" {
            // The other product still has the outputs. A waiter that needs them never returns.
            assert_eq!(platform.join().unwrap(), BuildResult::Current);
            assert_eq!(f.launcher.builds().len(), 1);
            continue;
        }
        // The wait names the other product once the request has looked at what was made.
        while !land
            .waits()
            .iter()
            .any(|wait| wait.contains("the build of tests in tree-01"))
        {
            thread::yield_now();
        }
        assert!(!platform.is_finished(), "{case}");
        assert_eq!(f.launcher.builds().len(), 1, "{case}");
        drop(next);
        f.launcher.release_one();
        let result = platform.join().unwrap();
        assert!(matches!(result, BuildResult::Built { .. }), "{case}");
        assert_eq!(f.launcher.builds().len(), 2, "{case}");
        assert_eq!(f.launcher.with(|s| s.max_active), 1, "{case}");
    }
}

/// `platform` stood aside for a reader. When the reader left, it waited for disk space while
/// `test-targets`, which makes the same binaries, went first. It kept waiting for a slot and
/// room of its own, and could then clean outputs, for a product that was already there.
#[test]
fn a_build_waiting_for_room_stops_once_another_build_made_its_product() {
    let mut f = named_packages("made-before-admission", "cargo test --no-run -p b --lib");
    let manager = Arc::try_unwrap(f.manager).ok().unwrap();
    let room = Arc::new(Tight::default());
    f.manager = Arc::new(manager.with_room(room.clone()));
    f.manager.hold_other_build();
    let gb = ignite_core::capacity::BYTES_PER_GB;
    f.manager.seed_growth("platform", &[50 * gb, 50 * gb]);
    f.manager.seed_growth("test-targets", &[gb, gb]);

    let reader =
        crate::build::hold_outputs(&f.dir, &names(&["target"]), &crate::build::Use::Read).unwrap();
    let spawn = |product: &'static str| {
        let manager = Arc::clone(&f.manager);
        thread::spawn(move || manager.ensure(&tree(), product, &[]))
    };
    let platform = spawn("platform");
    while f.manager.waiting_for_room() == 0 {
        thread::yield_now();
    }
    drop(reader);
    // Only the wait for room pauses on the disk probe.
    while !room.paused.load(std::sync::atomic::Ordering::SeqCst) {
        thread::yield_now();
    }
    // The product is still missing, so the build waits.
    assert!(!platform.is_finished());
    assert!(f.launcher.builds().is_empty());

    let whole = spawn("test-targets");
    f.launcher.wait_for(|s| s.active == 1);
    f.launcher.release_one();
    assert!(matches!(whole.join().unwrap(), BuildResult::Built { .. }));
    // Nothing else can free space now. A build still asking for its 50 GB would be refused.
    f.manager.end_other_build();
    f.launcher.release_one(); // Lets a second build finish and fail the assertions.
    assert_eq!(platform.join().unwrap(), BuildResult::Current);
    assert_eq!(f.launcher.builds().len(), 1);
    assert_eq!(f.manager.reserved_bytes(), 0);
}

/// Too little room for `platform`, and plenty for `test-targets`.
#[derive(Default)]
struct Tight {
    paused: std::sync::atomic::AtomicBool,
}

impl crate::build::DiskRoom for Tight {
    fn available(&self, _: &Path) -> Option<u64> {
        Some(20 * ignite_core::capacity::BYTES_PER_GB)
    }

    fn pause(&self, _: std::time::Duration) {
        self.paused.store(true, std::sync::atomic::Ordering::SeqCst);
        thread::yield_now();
    }
}

/// Both commands queued behind another user's cores. Give the standalone program its
/// grant first, even though the integration tests can link the same executable.
#[test]
fn a_landing_returns_the_first_grant_to_let_tests_link_its_program() {
    use super::super::programs_tests::{integration_fixture, tool_contents_for_check, write_tool};

    for (case, edit, replace) in [
        ("matching", false, true),
        ("edited", true, true),
        ("untouched", false, false),
    ] {
        let f = integration_fixture(&format!("landing-grants-{case}"));
        let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
        let land = steps.begin(
            Kind::Verb("land".to_owned()),
            Work {
                class: Some(Class::Land),
                ..Work::default()
            },
        );
        let start = |product: &'static str, packages: Vec<String>| {
            let (manager, land) = (f.manager.clone(), land.clone());
            thread::spawn(move || {
                let _entered = land.enter();
                manager.ensure(&tree(), product, &packages)
            })
        };
        write_tool(&f.dir, "previous");
        f.launcher.with(|s| s.cores_busy = true);
        let program = start("programs", vec![]);
        f.launcher.wait_for(|s| s.queued == 1);
        let tests = start("tests", names(&["b"]));
        f.launcher.wait_for(|s| s.queued == 2);
        f.launcher.with(|s| {
            s.grant_to = Some("build");
            s.granted = 1;
        });
        f.launcher.wait_for(|s| s.returned == 1 || s.active == 1);
        let yielded = f.launcher.with(|s| s.returned == 1);
        if !yielded {
            write_tool(&f.dir, "standalone");
            f.launcher.release_one();
            f.launcher.wait_for(|s| s.active == 0);
        }
        f.launcher.with(|s| {
            s.grant_to = None;
            s.cores_busy = false;
            s.granted = 1;
        });
        f.launcher.wait_for(|s| s.active == 1);
        if replace {
            write_tool(&f.dir, "integration tests");
        }
        if edit {
            f.git.set_object("b", oid('2'));
        }
        f.launcher.release_one();
        assert!(matches!(tests.join().unwrap(), BuildResult::Built { .. }));
        let shared = replace && !edit;
        if !shared {
            write_tool(&f.dir, "standalone");
        }
        f.launcher.release_one();
        let result = program.join().unwrap();
        assert_eq!(
            f.launcher.builds().len(),
            if shared { 1 } else { 2 },
            "{case}"
        );
        assert!(yielded, "{case}");
        assert_eq!(result == BuildResult::Current, shared, "{case}");
        let expected = if shared {
            "integration tests"
        } else {
            "standalone"
        };
        assert_eq!(tool_contents_for_check(&f.dir), expected, "{case}");
        if edit {
            assert!(!f.manager.current(&tree(), "programs", &[]));
        }
    }
}

/// A request already waiting on the larger build can use its snapshot as soon
/// as it finishes, without taking a second turn writing the same outputs.
#[test]
fn a_waiting_program_uses_the_bundle_that_just_finished() {
    let (f, id, path) = programs_tests::bundled_programs("bundle-wait", true);
    lock(&f.landing).push(id.clone());
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let land = steps.begin(
        Kind::Verb("land".into()),
        Work {
            class: Some(Class::Land),
            ..Work::default()
        },
    );
    let manager = f.manager.clone();
    let bundle = thread::spawn(move || manager.ensure(&id, "bundle", &[]));
    f.launcher.wait_for(|s| s.active == 1);
    let (manager, activity) = (f.manager.clone(), land.clone());
    let tool = thread::spawn(move || {
        let _entered = activity.enter();
        manager.ensure(&tree(), "programs", &[])
    });
    until_waiting(&f.manager, (0, 1));
    clock.advance(10.0);
    f.launcher.release_one();
    f.launcher.release_one();
    assert!(matches!(bundle.join().unwrap(), BuildResult::Built { .. }));
    assert!(matches!(tool.join().unwrap(), BuildResult::Current));
    assert_eq!(land.waited_for("build-outputs"), Some(10.0));
    assert_eq!(f.launched_builds(), 1);
    assert_eq!(programs_tests::tool_contents_for_check(&path), "original");
}

/// A repair can need only the smaller product. Neither an edit to its own
/// package nor an edit to the library it links may reuse the older bundle.
#[test]
fn a_program_builds_when_the_only_bundle_predates_an_edit() {
    for package in ["a", "b"] {
        let (f, id, path) =
            programs_tests::bundled_programs(&format!("old-bundle-{package}"), false);
        let steps = Steps::new(Arc::new(FakeClock::new(Timestamp::EPOCH)));
        let tip = steps.begin(
            Kind::Verb("tip-round".into()),
            Work {
                class: Some(Class::Tip),
                ..Work::default()
            },
        );
        let _entered = tip.enter();
        assert!(matches!(
            f.manager.ensure(&id, "bundle", &[]),
            BuildResult::Built { .. }
        ));
        f.git.set_object(package, oid('2'));
        programs_tests::write_tool(&path, "repaired");
        assert!(matches!(
            f.manager.ensure(&id, "programs", &[]),
            BuildResult::Built { .. }
        ));
        assert_eq!(f.launched_builds(), 2);
        assert_eq!(programs_tests::tool_contents_for_check(&path), "repaired");
    }
}

/// Whether `how` could use `directory` of the fixture's tree now.
fn free(f: &Fixture, directory: &str, how: &Use) -> bool {
    let directories = names(&[directory]);
    let tried = try_outputs(&f.dir, Some(&directories), how).unwrap();
    tried.is_some()
}

/// The Cargo command of a check, for [`TestLauncher::wait_for_cores`].
fn cargo_test(f: &Fixture) -> CommandSpec {
    CommandSpec {
        args: names(&["cargo", "test"]),
        cwd: f.dir.clone(),
        env: Vec::new(),
        class: ignite_core::protocol::Class::Land,
        cores: 8,
        resources: Vec::new(),
        grows: false,
        tree: None,
        ticket: None,
        hang_limit_s: None,
        reserve: None,
    }
}

/// On December 29, 2026 the engine tests of one session waited 311 s for cores while they held
/// the crates they share with the client. The client's build waited 332 s for them. Its product
/// writes nothing else that the tests use, and their Cargo had not started.
#[test]
fn a_check_queued_for_cores_lends_the_shared_crates_to_another_products_build() {
    let (f, clock, steps) = sharing_units("queued-check");
    let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let adds = Use::AddTo(names(&["units"]));
    thread::scope(|scope| {
        let (f, engine) = (&f, &engine);
        let (ran, started) = std::sync::mpsc::channel();
        let (finish, finished) = std::sync::mpsc::channel::<()>();
        let check = scope.spawn(move || {
            let _entered = engine.enter();
            let rust = crate::checks::cargo_runner(&f.dir, "rust", "app/out", true);
            let queued = rust.queued_for_test(&f.dir, "rust");
            let started = (f.launcher).wait_for_cores(&cargo_test(f), &queued);
            ran.send((started.is_ok(), queued.never_started())).unwrap();
            finished.recv().unwrap();
        });
        f.launcher.wait_for(|s| s.queued == 1);
        f.launcher.with(|s| s.cores_busy = false);
        let build = ensure(f, &client, "fixed");
        f.launcher.wait_for(|s| s.active == 1);
        assert_eq!(client.waited_for("outputs-in-use"), None);
        // The programs the check is about to run stay as they are, and no crate is deleted.
        assert!(!free(f, "app/out", &Use::Replace));
        assert!(!free(f, "units", &Use::Replace));

        // The cores come while the build still writes the crates, and go back.
        f.launcher.with(|s| s.granted = 1);
        f.launcher.wait_for(|s| s.returned == 1);
        until_said(engine, "land L-2 (the build of fixed");
        clock.advance(16.0);
        assert!(started.try_recv().is_err());
        f.launcher.release_one();
        assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
        assert_eq!(started.recv().unwrap(), (true, false));

        // Now its Cargo runs, and keeps builds out as before.
        assert!(!free(f, "units", &adds));
        finish.send(()).unwrap();
        check.join().unwrap();
    });
    assert!(free(&f, "units", &adds));
}

/// The build that used the lent crates may end partway, or the check may be stopped while it
/// waits for them. Its command must not start on what is there then.
#[test]
fn a_check_does_not_start_on_damaged_crates_or_after_a_stop() {
    for stops in [false, true] {
        let (f, _, steps) = sharing_units(if stops { "lent-stop" } else { "lent-damage" });
        fs::create_dir_all(f.dir.join("units")).unwrap();
        let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
        thread::scope(|scope| {
            let (f, engine) = (&f, &engine);
            let check = scope.spawn(move || {
                let _entered = engine.enter();
                let rust = crate::checks::cargo_runner(&f.dir, "rust", "app/out", true);
                let queued = rust.queued_for_test(&f.dir, "rust");
                let started = (f.launcher).wait_for_cores(&cargo_test(f), &queued);
                assert!(!free(f, "app/out", &Use::Replace));
                (started.is_ok(), queued.never_started(), queued.damaged())
            });
            f.launcher.wait_for(|s| s.queued == 1);
            f.launcher.with(|s| {
                s.cores_busy = false;
                s.failing = Some((None, false));
            });
            let build = ensure(f, &client, "fixed");
            f.launcher.wait_for(|s| s.active == 1);
            f.launcher.with(|s| s.granted = 1);
            f.launcher.wait_for(|s| s.returned == 1);
            if stops {
                engine.request_stop().unwrap();
                assert_eq!(check.join().unwrap(), (false, true, false));
                f.launcher.release_one();
            } else {
                f.launcher.release_one();
                assert_eq!(check.join().unwrap(), (false, true, true));
            }
            let failed = build.join().unwrap();
            assert!(matches!(failed, BuildResult::Failed { .. }), "{failed:?}");
        });
        assert!(free(&f, "app/out", &Use::Replace));
        assert!(free(&f, "units", &Use::Replace));
    }
}

/// A check that lints in one directory and tests in another kept both until its last test ended,
/// and the lint build of its own landing waited. Here `fixed` builds in `units`, which the check
/// has finished with. For the same check, no build could start before it ended, and now one does.
#[test]
fn a_build_starts_in_a_directory_that_a_running_adapter_has_finished_with() {
    let (f, _, steps) = sharing_units("adapter-gives-back");
    f.launcher.with(|s| s.cores_busy = false);
    let (check, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let _entered = check.enter();
    let adapter = crate::checks::adapter(&f.dir, "modules", "app/out");
    let build = ensure(&f, &client, "fixed");
    until_said(&client, "land L-1 (modules");
    let done = f.dir.join("finished");

    // Without a whole line that names one of its outputs, the check keeps them all.
    for text in ["", "units", "unit\nlib/out\n"] {
        fs::write(&done, text).unwrap();
        adapter.give_back(&done);
        assert!(!free(&f, "units", &Use::Read), "{text:?}");
    }
    assert_eq!(f.launcher.with(|s| s.active), 0);

    fs::write(&done, "units\n").unwrap();
    adapter.give_back(&done);
    f.launcher.wait_for(|s| s.active == 1);
    // The check still compiles in its other directory, and the build has this one to itself.
    assert!(!free(&f, "app/out", &Use::Read));
    assert!(!free(&f, "units", &Use::Read));
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));

    // A command that reads the directory keeps the next build out of it, even a stopped one.
    let reader = crate::build::hold_outputs(&f.dir, &names(&["units"]), &Use::Read).unwrap();
    let units = names(&["units"]);
    let looks = std::cell::Cell::new(0);
    let stopped = crate::build::hold_outputs_saying(
        &f.dir,
        Some(&units),
        &Use::Replace,
        "probe",
        &|| None,
        &|| looks.replace(looks.get() + 1) == 1,
    );
    assert!(stopped.is_err());
    assert!(!free(&f, "units", &Use::Replace));
    drop(reader);
    assert!(free(&f, "units", &Use::Replace));
    assert!(!free(&f, "app/out", &Use::Read));
    drop(adapter);
    assert!(free(&f, "app/out", &Use::Replace));
}

/// A check may run its command again, and then needs what the first one gave back. It waits for
/// the build that writes there now, and holds nothing if it is stopped meanwhile.
#[test]
fn an_adapter_that_runs_again_waits_for_the_directory_it_gave_back() {
    for stops in [false, true] {
        let (f, _, steps) = sharing_units(if stops { "again-stop" } else { "again" });
        f.launcher.with(|s| s.cores_busy = false);
        let (check, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
        let _entered = check.enter();
        let mut adapter = crate::checks::adapter(&f.dir, "modules", "app/out");
        let done = f.dir.join("finished");
        fs::write(&done, "units\n").unwrap();
        adapter.give_back(&done);
        let build = ensure(&f, &client, "fixed");
        f.launcher.wait_for(|s| s.active == 1);

        let looks = std::cell::Cell::new(0);
        let again = adapter.hold_given_back(&f.dir, "modules", &|| {
            looks.set(looks.get() + 1);
            if looks.get() == 2 {
                // It gave up the rest before it waited, and the build still has the directory.
                assert!(free(&f, "app/out", &Use::Replace));
                assert!(!free(&f, "units", &Use::Read));
                if !stops {
                    f.launcher.release_one();
                }
            }
            stops && looks.get() == 2
        });
        assert_eq!(again.is_err(), stops);
        assert_eq!(free(&f, "app/out", &Use::Read), stops);
        assert!(!free(&f, "units", &Use::Read));
        if stops {
            f.launcher.release_one();
        }
        assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
        drop(adapter);
        assert!(free(&f, "units", &Use::Replace));
    }
}
