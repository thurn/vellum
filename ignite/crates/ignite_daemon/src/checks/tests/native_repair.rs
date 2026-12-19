//! A native sweep past its repair deadline holds a spare landing tree that no landing stops.

use super::tip_families::native_fixture;
use super::*;

/// On jarvis, landings stopped a day-overdue frame-limits sweep each time they found no
/// free tree, so it never finished. Past its repair deadline the sweep takes a spare tree
/// that a landing cannot stop, and leaves the other tree for the landing.
#[test]
fn a_day_overdue_native_sweep_keeps_its_tree_through_a_landing() {
    sweep_through_a_landing(false);
}

/// On cygnus, with two landing trees, an idle audit held one, so a day-overdue sweep found
/// no spare tree and took the last free one under the stoppable holder; the next landing
/// stopped it 45 seconds into its build. Past its repair deadline the sweep stops the audit
/// instead, takes the audit's tree under the repair holder, and a landing that arrives
/// afterwards takes the other tree without stopping the sweep.
#[test]
fn a_day_overdue_native_sweep_stops_an_idle_audit_for_a_spare_tree() {
    sweep_through_a_landing(true);
}

/// A sweep its hub has just assigned a day late, with the reserve, on a machine with
/// `landing_trees` landing trees at the tip.
struct Late {
    world: World,
    hub: rusqlite::Connection,
    now: Timestamp,
    f: crate::trees::tests::Fixture,
    sweep: crate::main::NativeSweep,
    job: ignite_core::tipround::native::Coverage,
}

fn late_sweep(landing_trees: u32) -> Late {
    use crate::land::env::MachineTrees;
    use crate::main::NativeSweep;
    use ignite_core::fakes::FakeClock;
    use ignite_core::tipround::native::{REPAIR_AFTER_S, Request};
    use ignite_store::hub::tip_coverage::native;

    let (mut world, mut hub) = native_fixture();
    let now = Timestamp::EPOCH.plus_seconds(REPAIR_AFTER_S);
    world.ctx.clock = Arc::new(FakeClock::new(now));
    let f = crate::trees::tests::Fixture::with_landing(0, landing_trees, 1);
    let mut source = FakeTrees::new(&world.dir, &[]);
    source.head = f.tip();
    let checks = daemon(
        &world,
        ignite_store::local::open_in_memory().unwrap(),
        source,
    );
    let sweep = NativeSweep::new(
        checks,
        Arc::new(MachineTrees {
            trees: f.trees.clone(),
        }),
    );
    let claim = Request::Claim {
        master: f.tip(),
        yielding: None,
    };
    let late = native::apply(&mut hub, &world.ctx.machine, &claim, now).unwrap();
    assert!(late.reserve);
    let job = late.job.unwrap();
    Late {
        world,
        hub,
        now,
        f,
        sweep,
        job,
    }
}

/// A day-overdue sweep runs on a machine with two landing trees while a landing arrives. With
/// `audit`, an idle audit holds one of the trees when the sweep starts.
fn sweep_through_a_landing(audit: bool) {
    use crate::main::NativeSweep;
    use crate::steps::{Kind, Work};
    use ignite_core::ids::Handle;
    use ignite_store::hub::tip_coverage::native;
    use std::time::Duration;

    let Late {
        world,
        mut hub,
        now,
        f,
        sweep,
        job,
    } = late_sweep(2);
    let ctx = &world.ctx;
    let auditing = audit.then(|| {
        let owner = Handle::new("I-1").unwrap();
        f.record_handle(owner.as_str(), "running");
        let activity = crate::steps::global().begin(Kind::Verb("idle-job".into()), Work::default());
        activity.attach_handle(&owner);
        let lease = f
            .trees
            .lease_landing_keeping(crate::idle::AUDIT_HOLDER, Some(&owner), &f.tip(), 0)
            .unwrap()
            .expect("the audit takes a free tree");
        let (trees, job) = (f.trees.clone(), activity.clone());
        // The audit's commands end, and its job frees the tree before it exits.
        let stopping = std::thread::spawn(move || {
            assert!(job.wait_stop_requested(Duration::from_secs(60)));
            trees.release_landing(&lease.tree, None).unwrap();
            job.finish();
            lease.tree
        });
        (activity, stopping)
    });
    f.record_handle("N-8", "running");
    let work = crate::steps::global().begin(Kind::Verb(NativeSweep::NAME.into()), Work::default());
    work.attach_handle(&Handle::new("N-8").unwrap());
    let (started, running) = std::sync::mpsc::channel();
    let (finish, go) = std::sync::mpsc::channel::<()>();
    let go = std::sync::Mutex::new(go);
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        started.send(()).ok();
        go.lock()
            .unwrap()
            .recv_timeout(Duration::from_secs(60))
            .ok();
    }));
    let report = std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let _entered = work.enter();
            let result = sweep.report(ctx, &job, true);
            work.finish();
            result.unwrap()
        });
        running.recv_timeout(Duration::from_secs(60)).unwrap();
        let landing = f.trees.lease_landing("land", &f.tip()).unwrap();
        let landing = landing.expect("the landing takes the spare tree");
        assert!(f.trees.lease_landing("land", &f.tip()).unwrap().is_none());
        assert!(!work.stop_requested());
        let swept = world.launcher.runs.lock().unwrap()[0].tree.clone().unwrap();
        assert_ne!(swept, landing.tree);
        let row = f.trees.row(&swept).unwrap();
        assert_eq!(row.ticket.as_deref(), Some(crate::idle::REPAIR_HOLDER));
        if let Some((activity, _)) = &auditing {
            assert!(activity.stop_requested());
        }
        finish.send(()).unwrap();
        worker.join().unwrap()
    });
    if let Some((_, stopping)) = auditing {
        let freed = stopping.join().unwrap();
        let swept = world.launcher.runs.lock().unwrap()[0].tree.clone().unwrap();
        assert_eq!(swept, freed, "the sweep runs in the audit's tree");
    }
    native::apply(&mut hub, &ctx.machine, &report, now).unwrap();
    let row = native::active(&hub).unwrap().pop().unwrap();
    assert_eq!(row.verified, Some(f.tip()));
    assert_eq!((row.passed, row.total), (1, 1));
}

/// On jarvis, a tip round and a landing each held a landing tree and an idle job held the
/// third, so day-overdue `client-gate` and `client-frame-trend` sweeps found no spare tree,
/// and their last-tree lease, which ran as idle work, could not stop the idle job. They
/// retried for four hours with no tree. Now the overdue sweep stops the idle job and takes its
/// tree, and neither foreground lease moves. A landing that then finds no free tree stops the
/// sweep and takes its tree, and the sweep reports that it was stopped.
#[test]
fn a_day_overdue_native_sweep_takes_an_idle_jobs_tree_behind_tip_and_landing() {
    use crate::main::NativeSweep;
    use crate::steps::{Kind, Work};
    use ignite_core::ids::Handle;
    use ignite_core::tipround::native::Request;
    use ignite_store::hub::tip_coverage::native;
    use std::time::Duration;

    let Late {
        world,
        mut hub,
        now,
        f,
        sweep,
        job,
    } = late_sweep(3);
    let ctx = &world.ctx;

    // The tip round and a landing each hold a tree, and an idle audit holds the third.
    let tip = f
        .trees
        .lease_landing("tip round", &f.tip())
        .unwrap()
        .unwrap();
    let landing = f.trees.lease_landing("land", &f.tip()).unwrap().unwrap();
    let idle = Handle::new("I-1").unwrap();
    f.record_handle(idle.as_str(), "running");
    let audit = crate::steps::global().begin(Kind::Verb("idle-job".into()), Work::default());
    audit.attach_handle(&idle);
    let audit_tree = f
        .trees
        .lease_landing_keeping(crate::idle::AUDIT_HOLDER, Some(&idle), &f.tip(), 0)
        .unwrap()
        .expect("the audit takes the last free tree")
        .tree;
    let (trees, stopped_audit) = (f.trees.clone(), audit.clone());
    let audit_tree_freed = audit_tree.clone();
    let audit_exit = std::thread::spawn(move || {
        assert!(stopped_audit.wait_stop_requested(Duration::from_secs(60)));
        trees.release_landing(&audit_tree_freed, None).unwrap();
        stopped_audit.finish();
    });

    f.record_handle("N-9", "running");
    let work = crate::steps::global().begin(Kind::Verb(NativeSweep::NAME.into()), Work::default());
    work.attach_handle(&Handle::new("N-9").unwrap());
    let (started, running) = std::sync::mpsc::channel();
    let started = std::sync::Mutex::new(started);
    let swept = work.clone();
    // The sweep's command runs until a landing asks the sweep to stop.
    *world.launcher.on_run.lock().unwrap() = Some(Box::new(move || {
        started.lock().unwrap().send(()).ok();
        assert!(swept.wait_stop_requested(Duration::from_secs(60)));
    }));
    let (report, next) = std::thread::scope(|scope| {
        let worker = scope.spawn(|| {
            let _entered = work.enter();
            let result = sweep.report(ctx, &job, true);
            work.finish();
            result.unwrap()
        });
        running.recv_timeout(Duration::from_secs(60)).unwrap();
        audit_exit.join().unwrap();
        let ran = world.launcher.runs.lock().unwrap()[0].tree.clone().unwrap();
        assert_eq!(ran, audit_tree, "the sweep runs in the idle job's tree");
        let row = f.trees.row(&ran).unwrap();
        assert_eq!(row.ticket.as_deref(), Some(crate::idle::OVERDUE_HOLDER));
        for (lease, holder) in [(&tip, "tip round"), (&landing, "land")] {
            let row = f.trees.row(&lease.tree).unwrap();
            assert_eq!(
                row.ticket.as_deref(),
                Some(holder),
                "{holder} keeps its tree"
            );
        }
        assert!(!work.stop_requested());
        // The next landing finds every tree busy, stops the sweep and takes its tree.
        let next = f.trees.lease_landing("land", &f.tip()).unwrap();
        (worker.join().unwrap(), next)
    });
    let next = next.expect("the next landing takes the sweep's tree");
    assert_eq!(next.tree, audit_tree);
    let Request::Report {
        stopped,
        incomplete,
        ..
    } = &report
    else {
        panic!("expected a report, not {report:?}");
    };
    assert!(*stopped, "{incomplete:?}");
    native::apply(&mut hub, &ctx.machine, &report, now).unwrap();
    // The first landing finishes, and a landing after it gets that tree.
    f.trees
        .release_landing(&landing.tree, Some(&f.tip()))
        .unwrap();
    let after = f.trees.lease_landing("land", &f.tip()).unwrap().unwrap();
    assert_eq!(after.tree, landing.tree);
    assert_eq!(
        f.trees.row(&tip.tree).unwrap().ticket.as_deref(),
        Some("tip round")
    );
}
