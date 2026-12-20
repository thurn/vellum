use super::*;

/// The Linux client matrix ran for hours as one run, which stored no result until every check
/// had run. Each daemon restart ended it partway and the next attempt began again, so it never
/// finished. A sweep stores each batch's results before the next batch starts.
#[test]
fn a_native_sweep_stores_each_batch_before_running_the_next() {
    let mut world = world(
        r#"
[family.ios]
kind="regression"
adapter="jsonl"
platforms=["macos"]
native_tier="scheduled"
list="lister ios"
run="runner {checks}"
inputs=["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    let batch = crate::checks::split::NATIVE_BATCH;
    let mut inventory = String::new();
    for i in 0..=batch {
        writeln!(inventory, "{{\"check\":\"ios:{i:04}\"}}").unwrap();
    }
    *world.launcher.listing.lock().unwrap() = inventory;
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    let seen = Arc::new(Mutex::new(Vec::<Vec<String>>::new()));
    *world.launcher.on_run.lock().unwrap() = Some(Box::new({
        let (hub, seen) = (world.hub.clone(), seen.clone());
        move || {
            let stored = hub
                .stored_results()
                .iter()
                .map(|r| r.key.check.to_string())
                .collect();
            seen.lock().unwrap().push(stored);
        }
    }));
    let report = world
        .checks
        .run_native(&world.ctx, &tree(), "ios", true)
        .unwrap();
    assert_eq!(
        (report.0, report.1),
        (batch as u32 + 1, batch as u32 + 1),
        "{report:?}"
    );
    let seen: Vec<usize> = seen.lock().unwrap().iter().map(Vec::len).collect();
    assert_eq!(seen, [0, batch]);
}

/// The `client-corpus` sweep's 44 checks, about 5 minutes each, ran as one command for four
/// hours until its host went offline, and stored nothing. An exploration's checks are that
/// coarse, so its sweep stores each check's result before the next one runs.
#[test]
fn an_exploration_sweep_stores_each_check_before_running_the_next() {
    let mut world = world(
        r#"
[family.corpus]
kind="exploration"
adapter="jsonl"
platforms="any"
native_tier="scheduled"
stage="nightly"
schedule_hours=24
list="lister corpus"
next="nexter corpus"
run="runner {checks}"
inputs=["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    *world.launcher.listing.lock().unwrap() =
        "{\"check\":\"corpus:a\"}\n{\"check\":\"corpus:b\"}\n{\"check\":\"corpus:c\"}\n".into();
    world.ctx.config.candidate.enabled = true;
    world.ctx.config.gate.zero_extra_builds = true;
    world.ctx.config.gate.family_shares = true;
    let seen = Arc::new(Mutex::new(Vec::<usize>::new()));
    *world.launcher.on_run.lock().unwrap() = Some(Box::new({
        let (hub, seen) = (world.hub.clone(), seen.clone());
        move || seen.lock().unwrap().push(hub.stored_results().len())
    }));
    let report = world
        .checks
        .run_native(&world.ctx, &tree(), "corpus", true)
        .unwrap();
    assert_eq!((report.0, report.1), (3, 3), "{report:?}");
    assert_eq!(*seen.lock().unwrap(), [0, 1, 2]);
}

/// The last tree is unavailable to ordinary sweeps. A reserved sweep can
/// start there, yield to a landing, then finish at the original master.
#[test]
fn a_reserved_native_sweep_retries_the_pinned_target_after_preemption() {
    use crate::land::env::MachineTrees;
    use crate::main::NativeSweep;
    use crate::steps::{Kind, Work};
    use ignite_core::ids::Handle;
    use ignite_core::tipround::native::RESERVE_AFTER_S;
    use ignite_store::hub::tip_coverage::native;

    let (world, mut hub) = native_fixture();
    let ctx = &world.ctx;
    let due = Timestamp::EPOCH;
    let f = crate::trees::tests::Fixture::new(0, 1);
    let batch = crate::checks::split::NATIVE_BATCH;
    let count = 3 * batch;
    let mut inventory = String::new();
    for i in 0..count {
        writeln!(inventory, "{{\"check\":\"ios:{i:04}\"}}").unwrap();
    }
    *world.launcher.listing.lock().unwrap() = inventory;
    let restart = || {
        let mut source = FakeTrees::new(&world.dir, &[]);
        source.head = f.tip();
        let checks = daemon(
            &world,
            ignite_store::local::open(&world.dir.join("native.db")).unwrap(),
            source,
        );
        let trees = Arc::new(MachineTrees {
            trees: f.trees.clone(),
        });
        NativeSweep::new(checks, trees)
    };
    let sweep = restart();
    let claim = claim_at(f.tip());
    let early = native::apply(&mut hub, &ctx.machine, &claim, due).unwrap();
    assert!(!early.reserve);
    let report = sweep
        .report(ctx, &early.job.unwrap(), early.reserve)
        .unwrap();
    assert!(world.launcher.runs.lock().unwrap().is_empty());
    native::apply(&mut hub, &ctx.machine, &report, due).unwrap();

    let mut now = due.plus_seconds(RESERVE_AFTER_S);
    let next = claim_at(Commit::new("abcdef0").unwrap());
    drop(sweep);

    let activity = |id: &str| {
        f.record_handle(id, "running");
        let work =
            crate::steps::global().begin(Kind::Verb(NativeSweep::NAME.into()), Work::default());
        work.attach_handle(&Handle::new(id).unwrap());
        work
    };
    for (i, id) in ["N-8", "N-9"].into_iter().enumerate() {
        let sweep = restart();
        let late = native::apply(&mut hub, &ctx.machine, &next, now).unwrap();
        assert!(late.reserve);
        let (landing, report) = preempt_after_batch(&world, &f, &sweep, late, &activity(id));
        native::apply(&mut hub, &ctx.machine, &report, now).unwrap();
        let row = native::active(&hub).unwrap().pop().unwrap();
        assert_eq!(row.due, due);
        assert_eq!(row.target, Some(f.tip()));
        assert_eq!(row.verified, None);
        assert!(row.failure.is_some());

        let saved = batch * (i + 1);
        assert_eq!(world.hub.stored_results().len(), saved);
        assert_eq!((row.passed as usize, row.total as usize), (saved, count));
        now = row.next_try;
        // A turn while the landing still holds the only tree cannot
        // refresh or erase the measurement.
        let busy = native::apply(&mut hub, &ctx.machine, &next, now).unwrap();
        let empty = sweep.report(ctx, &busy.job.unwrap(), busy.reserve).unwrap();
        native::apply(&mut hub, &ctx.machine, &empty, now).unwrap();
        let pending = native::active(&hub).unwrap().pop().unwrap();
        assert_eq!(pending.measured, row.measured);
        assert_eq!((pending.passed, pending.total), (row.passed, row.total));
        assert_eq!(pending.verified, None);
        now = pending.next_try;
        f.trees.release_landing(&landing.tree, None).unwrap();
    }
    let sweep = restart();
    let retry = native::apply(&mut hub, &ctx.machine, &next, now).unwrap();
    let last = activity("N-10");
    let _entered = last.enter();
    let complete = sweep
        .report(ctx, &retry.job.unwrap(), retry.reserve)
        .unwrap();
    native::apply(&mut hub, &ctx.machine, &complete, now).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    assert_eq!(row.verified, Some(f.tip()));
    assert_eq!((row.passed as usize, row.total as usize), (count, count));
    assert_eq!(world.hub.stored_results().len(), count);
    let commands = world.launcher.commands("runner");
    assert_eq!(commands.len(), 5);
    assert_eq!(commands[1], commands[2]);
    assert_eq!(commands[3], commands[4]);
    assert_eq!(row.target, None);
}

fn preempt_after_batch(
    world: &World,
    f: &crate::trees::tests::Fixture,
    sweep: &crate::main::NativeSweep,
    late: ignite_core::tipround::native::Reply,
    work: &Arc<crate::steps::Activity>,
) -> (
    crate::trees::TreeLease,
    ignite_core::tipround::native::Request,
) {
    use ignite_core::traits::Reserve;
    use std::time::Duration;
    let job = late.job.unwrap();

    let running = work.clone();
    let (send, started) = std::sync::mpsc::channel();
    let commands = AtomicU64::new(0);
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        if commands.fetch_add(1, Ordering::Relaxed) == 1 {
            send.send(()).unwrap();
            assert!(running.wait_stop_requested(Duration::from_secs(60)));
        }
    }));
    let (landing, report) = std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let _entered = work.enter();
            let result = sweep.report(&world.ctx, &job, late.reserve);
            work.finish();
            result.unwrap()
        });
        started.recv_timeout(Duration::from_secs(60)).unwrap();
        let landing = f.trees.lease_landing("land", &f.tip()).unwrap().unwrap();
        (landing, worker.join().unwrap())
    });
    assert!(work.stop_requested());
    *world.launcher.on_run.lock().unwrap() = None;
    let builds = world.builds.requests_for();
    assert!(!builds.is_empty());
    for (_, who) in builds {
        assert_eq!(who.class, Class::Idle);
        assert_eq!(who.reserve, Some(Reserve::TipRound));
    }
    for command in world.launcher.runs.lock().unwrap().iter() {
        assert_eq!(command.tree.as_ref(), Some(&landing.tree));
        assert_eq!(command.class, Class::Tip);
        assert_eq!(command.reserve, Some(Reserve::TipRound));
        assert_eq!(command.cores, 1);
        assert!(!command.grows);
    }
    (landing, report)
}

#[test]
fn a_native_regression_resumes_after_two_checks_and_rechecks_changed_inputs() {
    use crate::steps::{Kind, Steps, Work};

    let mut w = world(
        r#"
[family.suite]
kind="regression"
adapter="jsonl"
platforms=["macos"]
native_tier="scheduled"
single_batch=true
native_per_check=true
list="lister suite"
run="runner {checks}"
inputs=["src"]
"#,
        &[],
        FakeHistory::default(),
    );
    w.ctx.config.candidate.enabled = true;
    w.ctx.config.gate.zero_extra_builds = true;
    *w.launcher.listing.lock().unwrap() = r#"{"check":"suite:a"}
{"check":"suite:b","inputs":["data/core.json"]}
{"check":"suite:c"}
{"check":"suite:d"}
{"check":"suite:e"}"#
        .into();
    let set_input = |id: &str| {
        // The listing tracks the directory and the check tracks the file.
        for path in ["data", "data/core.json"] {
            w.git.set_object(path, Oid::new(id.repeat(40)).unwrap());
        }
    };
    set_input("a");
    let sweep = || w.checks.run_native(&w.ctx, &tree(), "suite", true).unwrap();
    let commands = || {
        w.launcher
            .commands("runner")
            .into_iter()
            .map(|args| {
                assert_eq!(args.len(), 2);
                args[1].clone()
            })
            .collect::<Vec<_>>()
    };
    assert!(w.checks.single_batch().contains("suite"));

    // Stop while the third command is running. Its result must be discarded.
    let steps = Steps::new(w.ctx.clock.clone());
    let work = steps.begin(Kind::Verb("native".into()), Work::default());
    *w.launcher.on_run.lock().unwrap() = Some(Box::new({
        let work = work.clone();
        let started = AtomicU64::new(0);
        move || {
            if started.fetch_add(1, Ordering::Relaxed) == 2 {
                work.request_stop().unwrap();
            }
        }
    }));
    let partial = {
        let _entered = work.enter();
        sweep()
    };
    work.finish();
    *w.launcher.on_run.lock().unwrap() = None;
    assert_eq!(
        (partial.0, partial.1),
        (2, 5),
        "{partial:?}, {:?}",
        commands()
    );
    assert!(partial.3.is_some());
    assert_eq!(commands(), ["suite:a", "suite:b", "suite:c"]);

    assert_eq!(sweep(), (5, 5, None, None));
    assert_eq!(&commands()[3..], ["suite:c", "suite:d", "suite:e"]);

    // Only the second check reads the changed file. Its failure needs confirmation.
    set_input("b");
    w.launcher.script("suite:b", &[Some("fail"), Some("fail")]);
    let failed = sweep();
    assert_eq!(
        (failed.0, failed.1, failed.2),
        (4, 5, Some(name("suite:b")))
    );
    assert_eq!(&commands()[6..], ["suite:b", "suite:b"]);
    assert_eq!(sweep(), (5, 5, None, None));
    assert_eq!(&commands()[8..], ["suite:b"]);
}
