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
        uncovered: false,
        landed: false,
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

/// A landing resets a tree for 50 seconds, waits 20 more inside that, and then runs its checks,
/// which have a span of their own. The daemon restarts during the wait.
#[test]
fn a_slow_step_and_the_wait_inside_it_are_each_recorded_once_across_a_restart() {
    use ignite_core::fakes::FakeHub;

    let db = database();
    let runs = runs_folder("steps");
    let handle = running(&db, "L-4");
    let clock = Arc::new(FakeClock::new(T0));
    let start = |db| {
        Host::with_timing(
            HostParts {
                headless_dispatch: None,
                starter: Starter::new(&runs, None),
                builds: Arc::new(FakeBuilds::default()),
                landing: Arc::new(Landing::default()),
                db,
                steps: Arc::new(Steps::new(clock.clone())),
                clock: clock.clone(),
            },
            timing(),
        )
    };
    let doing = |step: &str, waiting: &[&str], uncovered: bool| StepUpdate {
        handle: handle.clone(),
        step: Some(step.to_owned()),
        waiting: waiting.iter().map(|&what| what.to_owned()).collect(),
        class: None,
        ticket: None,
        failed: Vec::new(),
        gate_notices: Vec::new(),
        gate: false,
        uncovered,
        landed: false,
    };
    let (reset, copy) = ("taking a landing tree", "a build directory copy");
    let first = start(db);
    let activity = first.remote(&context(), &handle).unwrap();
    // Nothing is known of the verb's time until its process reports.
    clock.advance(5.0);
    first.step(&context(), &doing(reset, &[], true));
    clock.advance(30.0);
    first.step(&context(), &doing(reset, &[copy], true));
    clock.advance(15.0);
    let saved = activity.waits_so_far(&handle);
    drop((activity, first));

    // The first daemon's watcher cannot write to the restored copy after the clock advances.
    let restored = database();
    running(&restored, handle.as_str());
    verb_waits::set(&lock(&restored), &saved).unwrap();
    clock.advance(6.0);
    let second = start(restored.clone());
    second.track_continuing(&handle);
    second.step(&context(), &doing(reset, &[copy], true));
    clock.advance(5.0);
    second.step(&context(), &doing(reset, &[], true));
    clock.advance(20.0);
    second.step(&context(), &doing("running 3 checks of unit", &[], false));
    clock.advance(100.0);

    let hub = Arc::new(FakeHub::default());
    let cache = crate::cache::ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        "m-1".parse().unwrap(),
        clock.clone(),
    );
    let activity = second.remote(&context(), &handle).unwrap();
    cache.record_waits_and_disk(&activity.test_snapshot(), "version");
    let records = hub.stored_records();
    assert_eq!(
        records[0].waiting_for.as_deref(),
        Some("6 s: the same landing process continued across the daemon restart")
    );
    let spans: Vec<_> = records
        .into_iter()
        .map(|r| {
            let at = r.at.seconds_since(T0);
            (r.family.unwrap(), at - r.wall_s, at)
        })
        .collect();
    assert_eq!(
        spans,
        [
            ("land:interrupted".to_owned(), 50.0, 56.0),
            ("land:step".to_owned(), 5.0, 35.0),
            ("land:step".to_owned(), 61.0, 81.0),
            ("land:tree-copy".to_owned(), 35.0, 50.0),
            ("land:tree-copy".to_owned(), 56.0, 61.0),
        ]
    );
    finish_row(
        &restored,
        &handle,
        "done",
        &Reply::text(Exit::Success, "landed\n"),
    );
    second.finished(&handle).unwrap();
    let _ = fs::remove_dir_all(&runs);
}

/// A cloud landing ends its session's right to send records when it tells the hub that it landed.
/// It waited 14 minutes for the turn of another landing, and the hub learned of that wait only
/// when the command ended, which was too late. The daemon now takes the waits before the landing
/// is reported, and a restart afterwards does not count them again.
#[test]
fn a_landings_waits_are_recorded_before_the_hub_hears_that_it_landed() {
    use ignite_core::fakes::FakeHub;

    let db = database();
    let runs = runs_folder("landed");
    let handle = running(&db, "L-5");
    let clock = Arc::new(FakeClock::new(T0));
    let host = Host::with_timing(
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
    );
    let turn = "the staging lease: it is the turn of t.9, which has lost 2 passes";
    let doing = |waiting: &[&str], landed: bool| StepUpdate {
        handle: handle.clone(),
        step: Some("pushing".to_owned()),
        waiting: waiting.iter().map(|&what| what.to_owned()).collect(),
        class: None,
        ticket: None,
        failed: Vec::new(),
        gate_notices: Vec::new(),
        gate: false,
        uncovered: false,
        landed,
    };
    host.step(&context(), &doing(&[turn], false));
    clock.advance(840.0);
    host.step(&context(), &doing(&[], false));
    clock.advance(60.0);
    let activity = host.remote(&context(), &handle).unwrap();
    host.save_waits(&handle, &activity);

    let waits = activity.waits_before_landing().unwrap();
    let hub = Arc::new(FakeHub::default());
    crate::cache::ResultCache::new(
        ignite_store::local::open_in_memory().unwrap(),
        hub.clone(),
        "m-1".parse().unwrap(),
        clock.clone(),
    )
    .record_waits_and_disk(&waits, "version");
    let [wait] = &hub.stored_records()[..] else {
        panic!("one record of the wait: {:?}", hub.stored_records());
    };
    assert_eq!(wait.family.as_deref(), Some("land:landing-turn"));
    // It is dated at its own end, a minute before the landing.
    assert_eq!((wait.at.seconds_since(T0), wait.wall_s), (840.0, 840.0));
    assert_eq!(wait.waiting_for, Some(format!("840 s: {turn}")));

    host.step(&context(), &doing(&[], true));
    assert!(activity.test_snapshot().by.is_empty());
    let saved = verb_waits::get(&lock(&db), handle.as_str()).unwrap();
    assert!(saved.is_empty(), "{saved:?}");
    finish_row(
        &db,
        &handle,
        "done",
        &Reply::text(Exit::Success, "landed\n"),
    );
    host.finished(&handle).unwrap();
    let _ = fs::remove_dir_all(&runs);
}
