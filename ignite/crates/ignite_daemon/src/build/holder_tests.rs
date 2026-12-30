//! What a worker sees while waiting for another command in the same tree.

use super::*;

/// What a build of session `s-1` says it waits for, while a test of `session` that listed its
/// checks when the tree was at `old` has held the outputs for 49 minutes and the tree is now at
/// `files`.
fn wait_behind_a_test(name: &str, session: &str, files: &str) -> String {
    let f = fixture(name, false);
    f.git.set_tree_id(&f.dir, files);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    let command = |verb: &str, session: &str, handle: &str| {
        let work = Work {
            session: Some(SessionId::new(session).unwrap()),
            ..Work::default()
        };
        let activity = steps.begin(Kind::Verb(verb.to_owned()), work);
        activity.attach_handle(&Handle::new(handle).unwrap());
        activity
    };
    let outputs = names(&["target"]);
    let test = command("test", session, "T-1");
    let reader = hold_outputs(&f.dir, &outputs, &Use::Read).unwrap();
    let record = {
        let _entered = test.enter();
        holders::record(&f.dir, "rust", &outputs, &Use::Read, false, || {
            Some("old".to_owned())
        })
    };
    assert!(record.is_some());
    clock.advance(49.0 * 60.0);
    let run = command("check", "s-1", "C-2");
    let waiter = {
        let (manager, run) = (Arc::clone(&f.manager), Arc::clone(&run));
        thread::spawn(move || {
            let _entered = run.enter();
            manager.ensure(&tree(), "tests", &[])
        })
    };
    while run.waits().is_empty() {
        assert!(!waiter.is_finished(), "{:?}", waiter.join());
        thread::yield_now();
    }
    let said = run.waits().remove(0);
    assert!(f.launcher.builds().is_empty());
    drop((record, reader));
    let result = waiter.join().unwrap();
    assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    said
}

/// A worker's build waited nine minutes for its own earlier test, and was told only that
/// published products were in use.
#[test]
fn a_build_names_the_test_of_its_own_session_that_it_waits_for() {
    let said = wait_behind_a_test("own-test", "s-1", "old");
    assert_eq!(
        said,
        "your own test T-1 (rust, 49 min), which reads the outputs this build replaces"
    );
    assert_eq!(crate::steps::waited::cause(&said, false), "outputs-in-use");
}

#[test]
fn a_build_says_when_its_own_tests_results_are_for_old_files() {
    let said = wait_behind_a_test("own-old-test", "s-1", "new");
    assert_eq!(
        said,
        "your own test T-1 (rust, 49 min), which reads the outputs this build replaces; its \
         results are for the old files: `ignite stop T-1`"
    );
    assert_eq!(crate::steps::waited::cause(&said, false), "outputs-in-use");
}

#[test]
fn a_build_waiting_for_another_sessions_test_does_not_name_it() {
    let said = wait_behind_a_test("other-test", "s-2", "new");
    assert_eq!(said, "published products in use in tree-01");
}

impl TestLauncher {
    /// Waits as the supervised launcher does while `cores_busy` is set, and returns the command
    /// to start. The error is the result of a command that is not to run.
    pub(crate) fn wait_for_cores(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
    ) -> std::result::Result<CommandSpec, RunResult> {
        while self.with(|s| s.cores_busy) {
            held.give_up();
            self.with(|s| s.queued += 1);
            self.wait_for(|s| s.granted > 0 && s.grant_to.is_none_or(|arg| spec.args[1] == arg));
            self.with(|s| {
                s.granted -= 1;
                s.queued -= 1;
            });
            if held.take_back() {
                break;
            }
            self.with(|s| s.returned += 1);
            if !held.wait_for_turn() {
                return Err(RunResult {
                    exit: None,
                    output: PathBuf::new(),
                    usage: Usage::default(),
                    hung: false,
                });
            }
        }
        let args = held.arguments().unwrap_or_else(|| spec.args.clone());
        Ok(CommandSpec {
            args,
            ..spec.clone()
        })
    }
}

/// `programs` waits for cores when `other` is asked for. Returns the fixture, their results and
/// the commands, once `meanwhile` has run and the cores have come.
fn late_sibling(
    name: &str,
    meanwhile: impl FnOnce(&Fixture),
) -> (Fixture, [BuildResult; 2], Vec<Vec<String>>) {
    let f = programs_tests::staged_pair(name, programs_tests::OTHER);
    f.launcher.with(|s| s.cores_busy = true);
    let ask = |product| {
        let manager = Arc::clone(&f.manager);
        thread::spawn(move || manager.ensure(&tree(), product, &[]))
    };
    let first = ask("programs");
    f.launcher.wait_for(|s| s.queued == 1);
    meanwhile(&f);
    let second = ask("other");
    until_waiting(&f.manager, (0, 1));
    f.launcher.with(|s| {
        s.cores_busy = false;
        s.granted = 1;
    });
    let results = [first.join().unwrap(), second.join().unwrap()];
    let builds = f.launcher.builds();
    (f, results, builds)
}

fn makes(build: &[String], bin: &str) -> bool {
    build.windows(2).any(|pair| pair == ["--bin", bin])
}

/// The sibling's sources are newer than those the waiting build was asked for, so one command
/// cannot answer both.
#[test]
fn a_sibling_asked_for_after_an_edit_is_built_from_the_new_inputs() {
    let (f, _, builds) = late_sibling("late-edited", |f| f.git.set_object("b", oid('2')));
    assert_eq!(builds.len(), 2);
    assert!(makes(&builds[0], "tool") && !makes(&builds[0], "other"));
    assert!(makes(&builds[1], "other") && !makes(&builds[1], "tool"));
    assert!(f.manager.current(&tree(), "other", &[]));
    assert!(!f.manager.current(&tree(), "programs", &[]));
}

/// A failure of the command that took the sibling in says nothing about either program alone.
#[test]
fn a_failed_build_that_took_a_sibling_in_leaves_each_to_build_alone() {
    let (f, results, builds) = late_sibling("late-failed", |f| {
        f.launcher
            .with(|s| s.fail_with.push_back("compile error".into()));
    });
    let both: Vec<_> = builds
        .iter()
        .map(|build| (makes(build, "tool"), makes(build, "other")))
        .collect();
    assert_eq!(both, [(true, true), (true, false), (false, true)]);
    for result in results {
        assert!(matches!(result, BuildResult::Built { .. }), "{result:?}");
    }
    assert!(f.manager.current(&tree(), "programs", &[]));
    assert!(f.manager.current(&tree(), "other", &[]));
}

/// A repair of a damaged directory runs the command again, and must make the sibling too
/// before its program is published.
#[test]
fn a_repaired_build_makes_the_sibling_it_took_in_again() {
    let (f, results, builds) = late_sibling("late-damaged", |f| {
        f.launcher.with(|s| {
            s.fail_with
                .push_back(crate::build::tests::repair::LINK_FAILURE.into());
        });
    });
    assert_eq!(builds.len(), 2);
    assert_eq!(builds[0], builds[1]);
    assert!(makes(&builds[1], "tool") && makes(&builds[1], "other"));
    assert!(matches!(results[0], BuildResult::Built { .. }));
    assert_eq!(results[1], BuildResult::Current);
    assert!(f.manager.current(&tree(), "other", &[]));
}

/// A fixture whose `tests` and `fixed` share only the directory `units`, and whose builds wait
/// for cores.
pub(super) fn sharing_units(name: &str) -> (Fixture, Arc<FakeClock>, Steps) {
    let f = fixture(name, true);
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    for (product, own) in [("tests", "app/out"), ("fixed", "lib/out")] {
        manifest.products.get_mut(product).unwrap().outputs = names(&["units", own]);
    }
    f.manager.settings.manifest.set(manifest);
    f.launcher.with(|s| s.cores_busy = true);
    let clock = Arc::new(FakeClock::new(Timestamp::EPOCH));
    let steps = Steps::new(clock.clone());
    (f, clock, steps)
}

pub(super) fn landing(steps: &Steps, handle: &str) -> Arc<crate::steps::Activity> {
    let work = Work {
        session: Some(SessionId::new("s-1").unwrap()),
        ..Work::default()
    };
    let activity = steps.begin(Kind::Verb("land".to_owned()), work);
    activity.attach_handle(&Handle::new(handle).unwrap());
    activity
}

pub(super) fn ensure(
    f: &Fixture,
    work: &Arc<crate::steps::Activity>,
    product: &'static str,
) -> thread::JoinHandle<BuildResult> {
    let (manager, work) = (Arc::clone(&f.manager), Arc::clone(work));
    thread::spawn(move || {
        let _entered = work.enter();
        manager.ensure(&tree(), product, &[])
    })
}

pub(super) fn until_said(work: &crate::steps::Activity, part: &str) {
    while !work.waits().iter().any(|wait| wait.contains(part)) {
        thread::yield_now();
    }
}

/// A build held its outputs through its whole wait for cores, and another build of the tree
/// asked for cores only after it had run. The other build now runs meanwhile. If the first gets
/// its cores while the other still writes, it gives them back and waits for the outputs.
#[test]
fn a_build_waiting_for_cores_leaves_its_outputs_to_another_build() {
    let (f, clock, steps) = sharing_units("queued-build");
    let (client, engine) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let first = ensure(&f, &client, "tests");
    f.launcher.wait_for(|s| s.queued == 1);

    f.launcher.with(|s| s.cores_busy = false);
    let second = ensure(&f, &engine, "fixed");
    f.launcher.wait_for(|s| s.active == 1);
    assert_eq!(f.launcher.builds().len(), 1);

    f.launcher.with(|s| s.granted = 1);
    f.launcher.wait_for(|s| s.returned == 1);
    until_said(&client, "the build of fixed in tree-01 (ignite land L-2)");
    assert_eq!(f.launcher.builds().len(), 1);
    clock.advance(12.0);

    f.launcher.release_one();
    assert!(matches!(second.join().unwrap(), BuildResult::Built { .. }));
    f.launcher.wait_for(|s| s.builds == 2);
    f.launcher.release_one();
    assert!(matches!(first.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(f.launcher.with(|s| s.max_active), 1);
    assert_eq!(engine.waited_for("build-outputs"), None);
    assert_eq!(client.waited_for("build-outputs"), Some(12.0));
}

/// A command can read the finished programs while a build that will replace them waits for
/// cores. The build does not start until the reader is done, and its wait names the reader.
#[test]
fn a_build_waiting_for_cores_leaves_its_outputs_to_a_reader() {
    let (f, clock, steps) = sharing_units("queued-reader");
    let (client, reader) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let build = ensure(&f, &client, "tests");
    f.launcher.wait_for(|s| s.queued == 1);

    let outputs = names(&["app/out"]);
    let locks = hold_outputs(&f.dir, &outputs, &Use::Read).unwrap();
    let record = {
        let _entered = reader.enter();
        holders::record(&f.dir, "script", &outputs, &Use::Read, false, || None)
    };
    f.launcher.with(|s| {
        s.cores_busy = false;
        s.granted = 1;
    });
    f.launcher.wait_for(|s| s.returned == 1);
    until_said(&client, "land L-2 (script");
    assert!(f.launcher.builds().is_empty());
    clock.advance(30.0);

    drop((record, locks));
    f.launcher.wait_for(|s| s.builds == 1);
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(
        client.test_snapshot().details["outputs-in-use"],
        "30 s: tests waited for land L-2 (script)"
    );
}

/// A build that is stopped while another has its outputs says nothing about those outputs.
#[test]
fn a_build_stopped_while_it_waits_for_cores_does_not_mark_the_outputs_damaged() {
    let (f, _, steps) = sharing_units("queued-stopped");
    let (client, engine) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let first = ensure(&f, &client, "tests");
    f.launcher.wait_for(|s| s.queued == 1);
    f.launcher.with(|s| s.cores_busy = false);
    fs::create_dir_all(f.dir.join("units")).unwrap();
    let second = ensure(&f, &engine, "fixed");
    f.launcher.wait_for(|s| s.active == 1);

    client.request_stop().unwrap();
    f.launcher.with(|s| s.granted = 1);
    let stopped = first.join().unwrap();
    assert!(matches!(stopped, BuildResult::Failed { .. }), "{stopped:?}");
    let suspect = f.dir.join("units").join(crate::build::repair::SUSPECT_FILE);
    assert!(!suspect.exists());
    f.launcher.release_one();
    assert!(matches!(second.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(f.launcher.builds().len(), 1);
}

/// The engine's tests and the client's tests of one landing took turns, although both had been
/// built and neither read the other's programs: each held the crates they share alone.
#[test]
fn two_built_checks_share_the_crates_that_a_build_still_waits_for() {
    let (f, clock, steps) = sharing_units("shared-crates");
    f.launcher.with(|s| s.cores_busy = false);
    let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let running = |work: &Arc<crate::steps::Activity>, family, own| {
        let _entered = work.enter();
        crate::checks::cargo_runner(&f.dir, family, own, true)
    };
    let rust = running(&engine, "rust", "app/out");
    // Had the crates been held alone, this would wait for `rust` and never return.
    let client_test = running(&client, "client-test", "lib/out");
    assert!(client.waits().is_empty());

    // The build writes the crates and the programs of `rust`. It waits for both.
    let builder = landing(&steps, "L-3");
    let build = ensure(&f, &builder, "tests");
    until_said(&builder, "land L-1 (rust");
    until_said(&builder, "land L-2 (client-test");
    clock.advance(30.0);
    assert!(f.launcher.builds().is_empty());
    drop((rust, client_test));
    f.launcher.wait_for(|s| s.builds == 1);
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(
        builder.test_snapshot().details["outputs-in-use"],
        "30 s: tests waited for land L-1 (rust) and land L-2 (client-test)"
    );
}

/// Starts a check of `family` whose Cargo command uses the shared crates and `own`.
fn start_check(
    f: &Fixture,
    work: &Arc<crate::steps::Activity>,
    family: &'static str,
    own: &'static str,
    current: bool,
) -> thread::JoinHandle<()> {
    let (dir, work) = (f.dir.clone(), work.clone());
    thread::spawn(move || {
        let _entered = work.enter();
        drop(crate::checks::cargo_runner(&dir, family, own, current));
    })
}

/// Cargo would compile for a check whose products are not current, or replace the programs of
/// another check of the same product. Either waits, and names only the command in its way.
#[test]
fn a_check_that_could_replace_what_another_reads_waits_for_it() {
    let (f, clock, steps) = sharing_units("cargo-conflicts");
    for (case, (own, current, holder)) in [
        ("lib/out", false, "land L-1 (rust) and land L-2 (iroh)"),
        ("app/out", true, "land L-1 (rust)"),
    ]
    .into_iter()
    .enumerate()
    {
        let (first, other) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
        let hold = |work: &Arc<crate::steps::Activity>, family, own| {
            let _entered = work.enter();
            crate::checks::cargo_runner(&f.dir, family, own, true)
        };
        let rust = hold(&first, "rust", "app/out");
        let iroh = hold(&other, "iroh", "other/out");
        let waiter = landing(&steps, &format!("L-1{case}"));
        let check = start_check(&f, &waiter, "client-test", own, current);
        while waiter.waits().is_empty() {
            assert!(!check.is_finished());
            thread::yield_now();
        }
        clock.advance(15.0);
        drop((rust, iroh));
        check.join().unwrap();
        assert_eq!(
            waiter.test_snapshot().details["outputs-in-use"],
            format!("15 s: client-test waited for {holder}")
        );
    }
}

/// A check that finds the shared crates damaged takes them alone before it deletes any.
#[test]
fn a_check_waits_for_other_readers_before_it_clears_shared_crates() {
    let (f, clock, steps) = sharing_units("clear-crates");
    let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let rust = {
        let _entered = engine.enter();
        crate::checks::cargo_runner(&f.dir, "rust", "app/out", true)
    };
    let (cleared, seen) = std::sync::mpsc::channel();
    let (finish, finished) = std::sync::mpsc::channel::<()>();
    let clearing = {
        let (dir, client) = (f.dir.clone(), client.clone());
        thread::spawn(move || {
            let _entered = client.enter();
            let mut check = crate::checks::cargo_runner(&dir, "client-test", "lib/out", true);
            let held = check.hold_alone(&dir, "client-test", &|| None, &|| false);
            cleared.send(held.is_ok()).unwrap();
            finished.recv().unwrap();
        })
    };
    while client.waits().is_empty() {
        assert!(!clearing.is_finished());
        thread::yield_now();
    }
    clock.advance(5.0);
    drop(rust);
    assert!(seen.recv().unwrap());
    assert_eq!(
        client.test_snapshot().details["outputs-in-use"],
        "5 s: client-test waited for land L-1 (rust)"
    );
    let units = names(&["units"]);
    let free = || {
        let tried = std::cell::Cell::new(false);
        let (once, none) = (|| tried.replace(true), || None);
        crate::build::hold_outputs_saying(&f.dir, Some(&units), &Use::Read, "probe", &none, &once)
            .is_ok()
    };
    assert!(!free());
    finish.send(()).unwrap();
    clearing.join().unwrap();
    assert!(free());
}

/// A landing's warm Nextest run shares its programs with live readers. A writer
/// still waits, without pinning a reader or a build in another profile.
#[test]
fn a_current_landing_shares_live_programs_while_a_writer_waits() {
    let (f, _, steps) = sharing_units("landing-live-readers");
    let mut manifest = (*f.manager.settings.manifest.get()).clone();
    manifest.products.get_mut("lint").unwrap().outputs = names(&["app/lint"]);
    f.manager.settings.manifest.set(manifest);
    f.launcher.with(|s| s.cores_busy = false);
    let reader = landing(&steps, "L-1");
    let writer = landing(&steps, "L-2");
    let other = landing(&steps, "L-3");
    let profile = names(&["app/out"]);
    let check = {
        let _entered = reader.enter();
        crate::checks::cargo_runner(&f.dir, "rust", "app/out", true)
    };
    let build = ensure(&f, &writer, "tests");
    until_said(&writer, "land L-1 (rust");
    let probe = |how| crate::build::try_outputs(&f.dir, Some(&profile), &how).unwrap();
    let live = probe(Use::Read).expect("live readers share the program");
    assert!(probe(Use::Cargo(names(&["units"]))).is_none());
    assert!(probe(Use::Replace).is_none());
    let lint = ensure(&f, &other, "lint");
    f.launcher.wait_for(|s| s.active == 1);
    f.launcher.release_one();
    assert!(matches!(lint.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(other.waited_for("build-outputs"), None);
    drop(check);
    assert!(probe(Use::Replace).is_none());
    drop(live);
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
}

/// The client's build waited until the last of a landing's engine tests had run, although all
/// were compiled long before, because both products keep their compiled crates in one directory. The build now starts once the tests run. A build of the tests' own product still
/// waits, and so does anything that would delete the crates.
#[test]
fn a_build_of_another_product_starts_while_tests_still_run() {
    let (f, clock, steps) = sharing_units("tests-running");
    f.launcher.with(|s| s.cores_busy = false);
    let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let rust = {
        let _entered = engine.enter();
        crate::checks::cargo_runner(&f.dir, "rust", "app/out", true)
    };
    // While Cargo may still run for the tests, the build of the client waits.
    let unrelated = ensure(&f, &client, "fixed");
    until_said(&client, "land L-1 (rust");
    clock.advance(5.0);
    assert!(f.launcher.builds().is_empty());
    rust.tests_started();
    f.launcher.wait_for(|s| s.active == 1);

    let same = landing(&steps, "L-3");
    let replacing = ensure(&f, &same, "tests");
    f.launcher.release_one();
    let built = unrelated.join().unwrap();
    assert!(matches!(built, BuildResult::Built { .. }), "{built:?}");
    until_said(&same, "land L-1 (rust");
    let (units, own) = (names(&["units"]), names(&["app/out"]));
    let free = |dirs, how: Use| {
        let tried = crate::build::try_outputs(&f.dir, Some(dirs), &how);
        tried.unwrap().is_some()
    };
    assert!(!free(&units, Use::Replace));
    assert!(!free(&own, Use::Replace));
    assert!(free(&units, Use::Read) && free(&own, Use::Read));
    clock.advance(60.0);
    assert_eq!(f.launcher.builds().len(), 1);

    drop(rust);
    f.launcher.wait_for(|s| s.builds == 2);
    f.launcher.release_one();
    let built = replacing.join().unwrap();
    assert!(matches!(built, BuildResult::Built { .. }), "{built:?}");
    assert!(free(&units, Use::Replace));
    let waited =
        |work: &crate::steps::Activity| work.test_snapshot().details["outputs-in-use"].clone();
    assert_eq!(waited(&client), "5 s: fixed waited for land L-1 (rust)");
    assert_eq!(waited(&same), "60 s: tests waited for land L-1 (rust)");
}

/// A failed test runs once more through Cargo, which would wait for the build that has started
/// to add to the crates. The check waits for that build first, and its record names it.
#[test]
fn a_second_run_of_the_tests_waits_for_the_build_that_adds_crates() {
    let (f, clock, steps) = sharing_units("tests-again");
    f.launcher.with(|s| s.cores_busy = false);
    let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let (narrowed, tests_run) = std::sync::mpsc::channel();
    let (fail, failed) = std::sync::mpsc::channel::<()>();
    let again = {
        let (dir, engine) = (f.dir.clone(), engine.clone());
        thread::spawn(move || {
            let _entered = engine.enter();
            let mut rust = crate::checks::cargo_runner(&dir, "rust", "app/out", true);
            rust.tests_started();
            narrowed.send(()).unwrap();
            failed.recv().unwrap();
            rust.hold_crates_again(&dir, "rust", &|| false).unwrap();
        })
    };
    tests_run.recv().unwrap();
    let build = ensure(&f, &client, "fixed");
    f.launcher.wait_for(|s| s.active == 1);
    fail.send(()).unwrap();
    until_said(&engine, "land L-2 (the build of fixed");
    clock.advance(20.0);
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    again.join().unwrap();
    assert_eq!(
        engine.test_snapshot().details["outputs-in-use"],
        "20 s: rust waited for land L-2 (the build of fixed)"
    );
}

/// A build that was ended partway leaves a mark, and the next build deletes what it left. It
/// needs the crates alone for that, so it waits for the tests even when it is of another product.
#[test]
fn a_build_that_clears_unfinished_crates_waits_for_running_tests() {
    let (f, _, steps) = sharing_units("tests-suspect");
    f.launcher.with(|s| s.cores_busy = false);
    let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    let rust = {
        let _entered = engine.enter();
        crate::checks::cargo_runner(&f.dir, "rust", "app/out", true)
    };
    rust.tests_started();
    fs::create_dir_all(f.dir.join("units")).unwrap();
    crate::build::repair::mark_suspect(&f.dir.join("units"));
    let build = ensure(&f, &client, "fixed");
    until_said(&client, "land L-1 (rust");
    assert!(f.launcher.builds().is_empty());
    drop(rust);
    f.launcher.wait_for(|s| s.active == 1);
    assert!(!crate::build::repair::is_suspect(&f.dir.join("units")));
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
}

/// A failed build deletes the crates that look damaged and builds once more. Tests of another
/// product may be running from the same directory, so it deletes nothing until they have ended.
#[test]
fn a_build_repairs_shared_crates_only_after_running_tests_end() {
    let (f, clock, steps) = sharing_units("tests-damaged");
    let (engine, client) = (landing(&steps, "L-1"), landing(&steps, "L-2"));
    f.launcher.with(|s| {
        s.cores_busy = false;
        let failure = super::super::repair::LINK_FAILURE;
        s.fail_with.push_back(failure.to_owned());
    });
    let deps = f.dir.join("units/debug/deps");
    fs::create_dir_all(&deps).unwrap();
    let damaged = deps.join("session-1d2e56b5d8df6699");
    fs::write(&damaged, "x").unwrap();
    let rust = {
        let _entered = engine.enter();
        crate::checks::cargo_runner(&f.dir, "rust", "app/out", true)
    };
    rust.tests_started();
    let build = ensure(&f, &client, "fixed");
    f.launcher.wait_for(|s| s.active == 1);
    f.launcher.release_one();
    until_said(&client, "land L-1 (rust");
    clock.advance(40.0);
    assert!(damaged.exists());
    assert_eq!(f.launcher.builds().len(), 1);
    drop(rust);
    f.launcher.wait_for(|s| s.builds == 2);
    assert!(!damaged.exists());
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    assert_eq!(
        client.test_snapshot().details["outputs-in-use"],
        "40 s: fixed waited for land L-1 (rust)"
    );
}

fn retest(steps: &Steps, handle: &str) -> Arc<crate::steps::Activity> {
    let work = Work {
        session: Some(SessionId::new("s-1").unwrap()),
        ..Work::default()
    };
    let activity = steps.begin(Kind::Verb("test".to_owned()), work);
    activity.attach_handle(&Handle::new(handle).unwrap());
    activity
}

/// A retest (`ignite test`) holds its own profile alone while Cargo runs, so before this fix it
/// kept the shared crates directory locked until its last test ended. Now it frees the shared
/// crates once tests start, letting another product build in the same retest while a build of
/// its own product still waits and names it once.
#[test]
fn a_retest_frees_shared_crates_for_other_products_while_keeping_its_own() {
    let (f, clock, steps) = sharing_units("retest-shared-crates");
    f.launcher.with(|s| s.cores_busy = false);
    let test = retest(&steps, "T-1");
    let rust = {
        let _entered = test.enter();
        crate::checks::cargo_runner(&f.dir, "rust", "app/out", true)
    };
    // While Cargo may still run in the retest, another product's build waits on the shared crates.
    let unrelated = ensure(&f, &test, "fixed");
    until_said(&test, "published products in use");
    clock.advance(5.0);
    assert!(f.launcher.builds().is_empty());

    // Once tests start, the shared crates are freed for additive builds, while `app/out` stays
    // protected and `.kept.units` still keeps repairs out.
    rust.tests_started();
    f.launcher.wait_for(|s| s.active == 1);
    let same = ensure(&f, &test, "tests");
    f.launcher.release_one();
    assert!(matches!(
        unrelated.join().unwrap(),
        BuildResult::Built { .. }
    ));
    until_said(&test, "published products in use");
    let (units, own) = (names(&["units"]), names(&["app/out"]));
    let free = |dirs, how: Use| {
        crate::build::try_outputs(&f.dir, Some(dirs), &how)
            .unwrap()
            .is_some()
    };
    assert!(!free(&units, Use::Replace));
    assert!(!free(&own, Use::Replace));
    assert!(!free(&own, Use::Read));
    clock.advance(30.0);
    assert_eq!(f.launcher.builds().len(), 1);

    drop(rust);
    f.launcher.wait_for(|s| s.builds == 2);
    f.launcher.release_one();
    assert!(matches!(same.join().unwrap(), BuildResult::Built { .. }));
    assert!(free(&units, Use::Replace));
    let snapshot = test.test_snapshot();
    assert_eq!(test.waited_for("outputs-in-use"), None);
    let waited = snapshot
        .by
        .iter()
        .find(|(cause, _)| cause.as_ref() == "outputs-in-use")
        .map(|(_, s)| *s);
    assert_eq!(waited, Some(35.0));
    assert_eq!(
        snapshot.details["outputs-in-use"],
        "30 s: tests waited for test T-1 (rust); 5 s: fixed waited for test T-1 (rust)"
    );
}

/// A live reader that only needs its product's own artifacts (`Use::ReadKept`) can run while
/// another product adds to the shared crates directory, and still waits on its own directory
/// with the building owner named and counted once.
#[test]
fn a_retest_reader_of_shared_crates_runs_beside_another_products_build() {
    let (f, clock, steps) = sharing_units("retest-reader");
    f.launcher.with(|s| s.cores_busy = false);
    let test = retest(&steps, "T-1");
    let build = ensure(&f, &test, "fixed");
    f.launcher.wait_for(|s| s.active == 1);

    // Reading `app/out` with shared `units` kept does not block on `fixed` building `lib/out`.
    let other_reader = crate::build::try_outputs(
        &f.dir,
        Some(&names(&["units", "app/out"])),
        &Use::ReadKept(names(&["units"])),
    )
    .unwrap();
    assert!(other_reader.is_some());
    drop(other_reader);

    // Reading `lib/out` (shared with `fixed`) still waits and names the build once.
    let reader = {
        let (dir, test) = (f.dir.clone(), test.clone());
        thread::spawn(move || {
            let _entered = test.enter();
            crate::build::hold_outputs_saying(
                &dir,
                Some(&names(&["units", "lib/out"])),
                &Use::ReadKept(names(&["units"])),
                "fixed",
                &|| None,
                &|| false,
            )
            .unwrap()
        })
    };
    until_said(&test, "published products in use before fixed");
    clock.advance(12.0);
    f.launcher.release_one();
    assert!(matches!(build.join().unwrap(), BuildResult::Built { .. }));
    drop(reader.join().unwrap());
    let snapshot = test.test_snapshot();
    let waited = snapshot
        .by
        .iter()
        .find(|(cause, _)| cause.as_ref() == "outputs-in-use")
        .map(|(_, s)| *s);
    assert_eq!(waited, Some(12.0));
    assert_eq!(
        snapshot.details["outputs-in-use"],
        "12 s: fixed waited for test T-1 (the build of fixed)"
    );
}

/// A build that stood aside keeps standing aside when `take_turn` sees the outputs free, until
/// `claim_outputs` runs after its locks are acquired.
#[test]
fn a_build_stays_aside_until_it_claims_its_outputs() {
    let (f, _, steps) = sharing_units("stay-aside");
    let plan = f.manager.plan(&tree(), "tests", &[]).unwrap();
    let flight = Arc::new(Flight::new(plan.product.outputs.clone(), None, None));
    let key = (plan.request.clone(), plan.hash.clone());
    lock(&f.manager.state)
        .flights
        .insert(key, Arc::clone(&flight));
    let guard = crate::build::flight::FlightGuard::new(
        &f.manager,
        plan.request.clone(),
        plan.hash.clone(),
        flight,
    );
    guard.stand_aside();
    assert!(guard.flight.stands_aside());
    assert!(matches!(
        guard.take_turn(&plan),
        crate::build::flight::Turn::Ours
    ));
    assert!(guard.flight.stands_aside());
    // Another build reserves the shared units between the turn check and the lock.
    f.launcher.with(|s| s.cores_busy = false);
    let other = ensure(&f, &landing(&steps, "L-1"), "fixed");
    f.launcher.wait_for(|s| s.active == 1);
    assert!(f.manager.try_plan(&plan, &guard).unwrap().is_none());
    assert!(guard.flight.stands_aside());
    f.launcher.release_one();
    assert!(matches!(other.join().unwrap(), BuildResult::Built { .. }));
    let _locks = f.manager.try_plan(&plan, &guard).unwrap().unwrap();
    assert!(!guard.flight.stands_aside());
    guard.finish(&BuildResult::Current, false);
}
