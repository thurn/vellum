//! A restarted daemon's build manager: a second manager over the same database and runs folder.

use std::fs::File;

use ignite_store::local::builds;

use super::*;
use crate::supervise::{ResultFile, SpecFile, SupervisedLauncher};

fn database(f: &Fixture) -> PathBuf {
    f.dir.join("daemon.db")
}

/// `f`'s manager, keeping its builds in the database at `path`.
fn stored(f: Fixture, path: &Path) -> Fixture {
    let manager = Arc::into_inner(f.manager).expect("the fixture holds the only manager");
    let conn = ignite_store::local::open(path).unwrap();
    Fixture {
        manager: Arc::new(manager.with_store(conn)),
        ..f
    }
}

/// A new manager over the same tree and database, as after a daemon restart.
fn restarted(f: &Fixture, path: &Path) -> Fixture {
    stored(manager_in(f.dir.clone(), Arc::clone(&f.git), false), path)
}

fn rows(path: &Path) -> Vec<ignite_store::local::rows::Build> {
    builds::all(&ignite_store::local::open(path).unwrap()).unwrap()
}

#[test]
fn a_restarted_manager_starts_no_build_for_a_product_the_tree_holds() {
    let f = fixture("restart-held", false);
    let db = database(&f);
    let f = stored(f, &db);
    let first = f.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert!(matches!(first, BuildResult::Built { .. }), "{first:?}");
    fs::create_dir_all(f.dir.join("target")).unwrap();
    fs::write(f.dir.join("target").join("CACHEDIR.TAG"), "x").unwrap();

    let again = restarted(&f, &db);
    assert_eq!(
        again.manager.ensure(&tree(), "tests", &names(&["b"])),
        BuildResult::Current
    );
    assert!(again.launcher.builds().is_empty());
    // A changed input still builds.
    again.git.set_object("a", oid('2'));
    let changed = again.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert!(matches!(changed, BuildResult::Built { .. }), "{changed:?}");
}

#[test]
fn a_restarted_manager_checks_both_feature_trees_before_reusing_a_larger_build() {
    let f = fixture("restart-pair", false);
    let db = database(&f);
    let f = stored(f, &db);
    let both = "a v0.1.0 (/t/a)|\nb v0.1.0 (/t/b)|\n";
    f.launcher.with(|s| {
        s.whole_tree = both.into();
        s.subset_tree = both.into();
    });
    let built = f.manager.ensure(&tree(), "tests", &names(&["a", "b"]));
    assert!(matches!(built, BuildResult::Built { .. }));
    fs::create_dir(f.dir.join("target")).unwrap();
    fs::write(f.dir.join("target/tests"), "binary").unwrap();

    let again = restarted(&f, &db);
    again.launcher.with(|s| {
        s.whole_tree = both.into();
        s.subset_tree = both.into();
    });
    assert_eq!(
        again.manager.ensure(&tree(), "tests", &names(&["a"])),
        BuildResult::Current
    );
    assert_eq!(again.launcher.tree_runs(), 3);
    assert!(again.launcher.builds().is_empty());
    assert_eq!(rows(&db).len(), 1);
}

/// Output directories deleted while no daemon ran mean the tree no longer holds the product.
#[test]
fn a_restarted_manager_builds_again_when_the_outputs_are_gone() {
    let f = fixture("restart-gone", false);
    let db = database(&f);
    let f = stored(f, &db);
    f.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert_eq!(rows(&db).len(), 1);

    let again = restarted(&f, &db);
    assert!(rows(&db).is_empty(), "the stale row is dropped");
    let built = again.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert!(matches!(built, BuildResult::Built { .. }), "{built:?}");
    assert_eq!(again.launcher.builds().len(), 1);
}

#[test]
fn a_restarted_manager_answers_a_failed_build_with_its_failure() {
    let f = fixture("restart-failed", false);
    let db = database(&f);
    let f = stored(f, &db);
    f.launcher.with(|s| s.failing = Some((Some(1), false)));
    let BuildResult::Failed { output, .. } = f.manager.ensure(&tree(), "tests", &names(&["b"]))
    else {
        panic!("the build should fail");
    };

    let again = restarted(&f, &db);
    let answer = again.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert_eq!(
        answer,
        BuildResult::Failed {
            output,
            usage: Usage::default(),
        }
    );
    assert!(again.launcher.builds().is_empty());
}

/// A daemon that remembered a build whose compiler the machine killed drops that failure when
/// it restarts, so the next request for the same inputs builds again.
#[test]
fn a_restarted_manager_drops_a_stored_failure_of_the_machine() {
    let f = fixture("restart-killed", false);
    let db = database(&f);
    let f = stored(f, &db);
    f.launcher.with(|s| s.failing = Some((Some(101), false)));
    let BuildResult::Failed { output, .. } = f.manager.ensure(&tree(), "tests", &names(&["b"]))
    else {
        panic!("the build should fail");
    };
    fs::write(
        &output,
        "error: could not compile `b` (lib)\n\nCaused by:\n  process didn't exit successfully: `rustc` (signal: 9, SIGKILL: kill)\n",
    )
    .unwrap();

    let again = restarted(&f, &db);
    let answer = again.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert!(matches!(answer, BuildResult::Built { .. }), "{answer:?}");
    assert_eq!(again.launcher.builds().len(), 1);
}

/// Forgetting a tree's builds also forgets them for the next daemon.
#[test]
fn forgetting_a_tree_clears_its_recorded_builds() {
    let f = fixture("restart-forget", false);
    let db = database(&f);
    let f = stored(f, &db);
    f.manager.ensure(&tree(), "tests", &names(&["b"]));
    f.manager.forget(&tree());
    assert!(rows(&db).is_empty());
}

/// The run directory of a build command that the previous daemon behind `first` started and
/// that still runs, with the file whose lock its supervisor holds until the test drops it.
fn left_running(first: &Fixture) -> (PathBuf, PathBuf, File) {
    left_running_scoped(first, None)
}

fn left_running_scoped(first: &Fixture, scope: Option<&[String]>) -> (PathBuf, PathBuf, File) {
    // The spec of a build command as the previous daemon started it.
    if let Some(names) = scope {
        first.manager.counted(&tree(), "tests", names).unwrap();
    } else {
        first.manager.ensure(&tree(), "tests", &names(&["b"]));
    }
    let started = first
        .launcher
        .with(|s| s.runs.last().cloned())
        .expect("a build ran");
    assert!(started.env.iter().any(|(name, _)| name == BUILD_KEY_ENV));

    let runs = first.dir.join("runs");
    let run = runs.join("00000000000000000001-1-0");
    fs::create_dir_all(&run).unwrap();
    let mut spec = SpecFile {
        args: started.args.clone(),
        tree_path: None,
        cwd: started.cwd.clone(),
        env: started.env.clone(),
        queued_s: 0.0,
        jobserver: None,
        build_jobs: None,
        hang_limit_s: None,
        grant: None,
    };
    spec.env
        .push((crate::adopt::HANDLE_VARIABLE.into(), "R-42".into()));
    fs::write(run.join("spec.json"), serde_json::to_vec(&spec).unwrap()).unwrap();
    let supervisor = File::create(run.join("lock")).unwrap();
    supervisor.lock().unwrap();
    (runs, run, supervisor)
}

/// Ends the supervisor of `run` with a result that says the command exited with `exit`.
fn finish(run: &Path, supervisor: File, exit: Option<i32>) {
    let result = ResultFile {
        exit,
        output: run.join("output.log"),
        usage: Usage::default(),
        hung: false,
    };
    fs::write(run.join("output.log"), "   Compiling rules v0.1.0\n").unwrap();
    fs::write(
        run.join("result.json"),
        serde_json::to_vec(&result).unwrap(),
    )
    .unwrap();
    drop(supervisor);
}

/// A build command that a previous daemon started and that still runs is waited for, not run
/// again, and its result is stored once.
#[test]
fn a_build_running_across_a_restart_is_joined_and_stored_once() {
    let first = fixture("restart-join", false);
    let (runs, run, supervisor) = left_running(&first);

    let db = first.dir.join("restarted.db");
    let again = restarted(&first, &db);
    let unfinished = || SupervisedLauncher::new(Path::new("ignite"), runs.clone()).unfinished();
    // A run in a tree the restarted daemon resets is not joined.
    assert_eq!(
        again
            .manager
            .rejoin(unfinished(), std::slice::from_ref(&first.dir)),
        0
    );
    assert_eq!(again.manager.rejoin(unfinished(), &[]), 1);

    let request = {
        let manager = Arc::clone(&again.manager);
        thread::spawn(move || manager.ensure(&tree(), "tests", &names(&["b"])))
    };
    until_waiting(&again.manager, (1, 0));
    finish(&run, supervisor, Some(0));

    let joined = request.join().unwrap();
    assert!(matches!(joined, BuildResult::Built { .. }), "{joined:?}");
    assert!(again.launcher.builds().is_empty(), "nothing ran again");
    assert!(run.join("collected").exists());
    let stored = rows(&db);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].outcome, builds::HELD);
    assert_eq!(
        again.manager.ensure(&tree(), "tests", &names(&["b"])),
        BuildResult::Current
    );
    assert!(unfinished().is_empty());
}

/// A build that a restart cut off is tried again by the next request for the same inputs. The
/// restarted daemon frees a landing tree whose owner will not run again by sending a signal to
/// every process inside it, which leaves no `ended` mark in the run, and the build's wrapper
/// (`uv run`) turns the signal into exit code 143. A rejoined build that fails with any code is
/// not remembered, since the restart may have ended it.
#[test]
fn a_build_cut_off_across_a_restart_is_built_again_by_the_next_request() {
    for (name, exit) in [("wrapper", Some(143)), ("code", Some(1)), ("signal", None)] {
        let first = fixture(&format!("restart-cut-{name}"), false);
        let (runs, run, supervisor) = left_running(&first);
        let db = first.dir.join("restarted.db");
        let again = restarted(&first, &db);
        let unfinished = SupervisedLauncher::new(Path::new("ignite"), runs).unfinished();
        assert_eq!(again.manager.rejoin(unfinished, &[]), 1);

        let request = {
            let manager = Arc::clone(&again.manager);
            thread::spawn(move || manager.ensure(&tree(), "tests", &names(&["b"])))
        };
        until_waiting(&again.manager, (1, 0));
        finish(&run, supervisor, exit);
        let joined = request.join().unwrap();
        assert!(
            matches!(joined, BuildResult::Failed { .. }),
            "{name}: {joined:?}"
        );
        assert!(
            rows(&db).iter().all(|row| row.outcome != builds::FAILED),
            "{name}: no failure is stored for the next daemon"
        );

        let next = again.manager.ensure(&tree(), "tests", &names(&["b"]));
        assert!(
            matches!(next, BuildResult::Built { .. }),
            "{name}: {next:?}"
        );
        assert_eq!(again.launcher.builds().len(), 1, "{name}: built once more");
    }
}

/// A seed copies a donor's build directories into another tree. That tree then holds the
/// donor's products, so it can be a donor in turn, at an input hash that no request matches, so
/// the next request for one still runs the build instead of trusting that the donor's inputs
/// were the tree's.
#[test]
fn a_copied_build_is_held_at_inputs_no_request_matches() {
    let f = fixture("copy-held", false);
    let db = database(&f);
    let f = stored(f, &db);
    f.manager.ensure(&tree(), "tests", &names(&["b"]));
    let target = ["target".to_owned()];
    let held = f.manager.held_in(&tree(), &target);
    assert_eq!(held.into_iter().collect::<Vec<_>>(), ["tests"]);
    assert!(f.manager.held_in(&tree(), &["other".to_owned()]).is_empty());

    let to = TreeId::new("tree-02").unwrap();
    f.manager.copy_held(&tree(), &to, &target);

    assert!(f.manager.has_built(&to, "tests"));
    let stored = rows(&db);
    let hash = |tree: &str| {
        stored
            .iter()
            .find(|row| row.tree == tree && row.product == "tests")
            .map(|row| row.hash.clone())
            .unwrap()
    };
    assert_ne!(
        hash("tree-02"),
        hash("tree-01"),
        "no request's inputs match the copy's"
    );
}

#[test]
fn restart_rejoins_only_the_matching_build_scope_and_never_publishes_a_private_result() {
    for (initial, requested) in [
        ("", "app"),
        ("app", "app"),
        ("app", ""),
        ("app", "core"),
        ("app", "ordinary"),
        ("app", "edited"),
        ("app", "other-product"),
    ] {
        let first = fixture(&format!("measurement-{initial}-{requested}"), false);
        let scope = |name: &str| {
            if name.is_empty() {
                vec![]
            } else {
                vec![name.to_owned()]
            }
        };
        let (runs, run, supervisor) = left_running_scoped(&first, Some(&scope(initial)));
        let db = first.dir.join("restarted.db");
        let again = restarted(&first, &db);
        let launcher = Arc::new(SupervisedLauncher::new(Path::new("ignite"), runs));
        let unfinished = launcher.unfinished();
        if requested == "edited" {
            first.git.set_object("a", oid('2'));
        }
        let generic = crate::adopt::AdoptingLauncher::over_runs(launcher, &[], &unfinished);
        assert_eq!(generic.waiting(), 0);
        assert_eq!(again.manager.rejoin(unfinished, &[]), 1);
        let spec: SpecFile =
            serde_json::from_slice(&fs::read(run.join("spec.json")).unwrap()).unwrap();
        let units = &spec.env.iter().find(|(k, _)| k == UNITS_ENV).unwrap().1;
        let unit = CompileUnit {
            crate_name: "app".into(),
            mode: crate::wrap::COUNT_MODE.into(),
            instructions: Some(41.),
            cpu_s: 1.,
            rebuilt: true,
            hash_changed: None,
        };
        if !initial.is_empty() {
            fs::write(units, serde_json::to_vec(&unit).unwrap()).unwrap();
        }
        let request = {
            let manager = Arc::clone(&again.manager);
            thread::spawn(move || {
                if requested == "other-product" {
                    manager
                        .counted(&tree(), "tests-less-b", &scope("app"))
                        .unwrap()
                } else if requested == "edited" {
                    manager.counted(&tree(), "tests", &scope("app")).unwrap()
                } else if requested == "ordinary" {
                    manager.ensure(&tree(), "tests", &[])
                } else {
                    manager
                        .counted(&tree(), "tests", &scope(requested))
                        .unwrap()
                }
            })
        };
        let joins = initial == requested;
        until_waiting(&again.manager, if joins { (1, 0) } else { (0, 1) });
        finish(&run, supervisor, Some(0));
        let BuildResult::Built { units, .. } = request.join().unwrap() else {
            panic!("expected a completed build")
        };
        assert_eq!(again.launcher.builds().len(), usize::from(!joins));
        assert_eq!(units, if joins { vec![unit] } else { Vec::new() });
        assert!(run.join("collected").exists());
        assert_eq!(rows(&db).len(), usize::from(requested == "ordinary"));
    }
}

#[test]
fn a_restarted_manager_requires_an_exact_stamp_for_each_merged_request() {
    let f = fixture("restart-merged", false);
    let db = database(&f);
    let f = stored(f, &db);
    let b = f.manager.plan(&tree(), "tests", &names(&["b"])).unwrap();
    let waiting = lock(&f.manager.state).pending.queue(&b, false).unwrap();
    let a = f.manager.ensure(&tree(), "tests", &names(&["a"]));
    drop(waiting);
    assert!(matches!(a, BuildResult::Built { .. }));
    assert_eq!(
        f.launcher.builds(),
        [names(&["cargo", "test", "--no-run", "-p", "a", "-p", "b"])]
    );
    fs::create_dir_all(f.dir.join("target")).unwrap();
    fs::write(f.dir.join("target/CACHEDIR.TAG"), "x").unwrap();
    let again = restarted(&f, &db);
    for packages in [names(&["a"]), names(&["b"]), names(&["b", "a"])] {
        assert!(again.manager.current(&tree(), "tests", &packages));
    }
    again.git.set_object("b", oid('2'));
    assert!(again.manager.current(&tree(), "tests", &names(&["a"])));
    assert!(!again.manager.current(&tree(), "tests", &names(&["b"])));
    assert!(!again.manager.current(&tree(), "tests", &names(&["a", "b"])));
}

/// A verb process that outlived a daemon restart, such as a tip round running checks, still
/// read the tree's published products when the restarted daemon adopted a build the old one had
/// started. The adopted build could not take the product writer lock, and every waiter got a
/// build failure, so the round left a family unlisted. The build is now interrupted: its outputs
/// are marked as ended partway, the waiters hear that the change is not at fault, no failure is
/// remembered, and the next request builds again.
#[test]
fn an_adopted_build_that_cannot_publish_is_interrupted_not_failed() {
    let first = fixture("restart-reader", false);
    let (runs, run, supervisor) = left_running(&first);
    let target = first.dir.join("target");
    fs::create_dir_all(&target).unwrap();
    let db = first.dir.join("restarted.db");
    let again = restarted(&first, &db);

    let reader = product_lock(&first.dir).unwrap();
    reader.lock_shared().unwrap();
    let unfinished = SupervisedLauncher::new(Path::new("ignite"), runs).unfinished();
    assert_eq!(again.manager.rejoin(unfinished, &[]), 1);
    let request = {
        let manager = Arc::clone(&again.manager);
        thread::spawn(move || manager.ensure(&tree(), "tests", &names(&["b"])))
    };
    until_waiting(&again.manager, (1, 0));
    finish(&run, supervisor, Some(0));

    let joined = request.join().unwrap();
    assert!(crate::build::repair::not_at_fault(&joined), "{joined:?}");
    assert!(target.join(crate::build::repair::SUSPECT_FILE).exists());
    assert!(rows(&db).iter().all(|row| row.outcome != builds::FAILED));

    drop(reader);
    let next = again.manager.ensure(&tree(), "tests", &names(&["b"]));
    assert!(matches!(next, BuildResult::Built { .. }), "{next:?}");
    assert_eq!(again.launcher.builds().len(), 1, "built once more");
}
