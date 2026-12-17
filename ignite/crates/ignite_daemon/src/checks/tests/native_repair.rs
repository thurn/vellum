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

/// A day-overdue sweep runs on a machine with two landing trees while a landing arrives. With
/// `audit`, an idle audit holds one of the trees when the sweep starts.
fn sweep_through_a_landing(audit: bool) {
    use crate::land::env::MachineTrees;
    use crate::main::NativeSweep;
    use crate::steps::{Kind, Work};
    use ignite_core::fakes::FakeClock;
    use ignite_core::ids::Handle;
    use ignite_core::tipround::native::{REPAIR_AFTER_S, Request};
    use ignite_store::hub::tip_coverage::native;
    use std::time::Duration;

    let (mut world, mut hub) = native_fixture();
    let now = Timestamp::EPOCH.plus_seconds(REPAIR_AFTER_S);
    world.ctx.clock = Arc::new(FakeClock::new(now));
    let ctx = &world.ctx;
    let f = crate::trees::tests::Fixture::with_landing(0, 2, 1);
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
    let late = native::apply(&mut hub, &ctx.machine, &claim, now).unwrap();
    assert!(late.reserve);
    let job = late.job.unwrap();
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
            let result = sweep.report(ctx, &job, late.reserve);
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
