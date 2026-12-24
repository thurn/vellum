//! The waits of a verb process that outlives the daemon it started under.

use ignite_store::local::verb_waits;

use super::*;

/// On December 24, 2026 a test waited 58 minutes for a benchmark resource. The daemon restarted
/// 98 seconds before the test ended, and the hub's records explained only those 98 seconds.
#[test]
fn a_restarted_daemon_adds_to_the_waits_recorded_before_it() {
    let db = database();
    let runs = runs_folder("waits");
    let handle = running(&db, "T-3");
    let clock = Arc::new(FakeClock::new(T0));
    let start = || {
        Host::with_timing(
            HostParts {
                headless_dispatch: None,
                starter: Starter::new(&runs, None),
                builds: Arc::new(FakeBuilds::default()),
                landing: Arc::new(Landing::default()),
                db: db.clone(),
                steps: Arc::new(Steps::new(clock.clone())),
                clock: clock.clone(),
            },
            timing(),
        )
    };
    let waiting = StepUpdate {
        handle: handle.clone(),
        step: Some("running counts".to_owned()),
        waiting: vec!["the shared resource pages".to_owned()],
        class: None,
        ticket: None,
        failed: Vec::new(),
        gate_notices: Vec::new(),
        gate: false,
    };
    let first = start();
    first.step(&context(), &waiting);
    clock.advance(3400.0);
    let activity = first.remote(&context(), &handle).unwrap();
    first.save_waits(&handle, &activity);
    drop((activity, first));

    let second = start();
    second.step(&context(), &waiting);
    clock.advance(98.0);
    let activity = second.remote(&context(), &handle).unwrap();
    assert_eq!(
        activity.test_snapshot().by,
        [("resource:pages".into(), 3498.0)]
    );

    finish_row(
        &db,
        &handle,
        "done",
        &Reply::text(Exit::Success, "passed\n"),
    );
    second.finished(&handle).unwrap();
    assert!(
        verb_waits::get(&lock(&db), handle.as_str())
            .unwrap()
            .is_empty()
    );
    let _ = fs::remove_dir_all(&runs);
}
