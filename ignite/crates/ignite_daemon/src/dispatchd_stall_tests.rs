//! How often a silent worker, or one whose command is stuck, is checked: once per silence or
//! stuck command, whatever the answer.

use super::cli_tests::{cli, tick};
use super::stall::{STUCK_COMMAND_S, STUCK_STEP_S};
use super::tests::{lock, rig, session, ticket_id};
use super::*;
use crate::clid::{FakeCliPool, SessionCheck};
use crate::supervise::RunLimit;
use ignite_core::traits::Clock;

#[path = "dispatchd_admission_tests.rs"]
mod admission;

#[test]
#[ignore = "run as the supervisor and its command by the cleanup watchdog test"]
fn cleanup_command_process() {
    use std::io::Write as _;
    use std::path::Path;

    let arg = std::env::args().next_back().unwrap();
    if arg.ends_with("spec.json") {
        println!();
        std::io::stdout().flush().unwrap();
        std::process::exit(crate::supervise::supervise(Path::new(&arg)));
    }
    crate::test_process::ChildGate::wait(&arg);
}

/// A rig whose one worker holds `T.1` and last ran a command at the start.
fn silent_worker() -> (super::tests::Rig, Arc<FakeCliPool>) {
    let rig = rig(&["cli-claude-00000001"]);
    let fake = cli(&rig, 1);
    rig.hold("cli-claude-00000001", "T.1");
    lock(&rig.host.commands).insert(
        session("cli-claude-00000001"),
        SessionCommand {
            command: "test x".to_owned(),
            since: rig.clock.now(),
            running: false,
        },
    );
    tick(&rig);
    rig.clock.advance(SILENT_S);
    (rig, fake)
}

#[test]
fn a_worker_answered_running_is_checked_again_only_after_another_silence() {
    let (rig, fake) = silent_worker();
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Running);
    tick(&rig);
    // The silence has not changed, but the worker was just seen running.
    advance_tick(&rig, 30.0);
    assert!(fake.sent().is_empty() && lock(&rig.host.releases).is_empty());
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    advance_tick(&rig, SILENT_S - 30.0);
    assert_eq!(fake.sent().len(), 1);
}

#[test]
fn a_release_that_fails_is_retried_at_the_next_check_without_another_reminder() {
    let (rig, fake) = silent_worker();
    *lock(&rig.host.fail_release) = true;
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    tick(&rig);
    assert_eq!(fake.sent()[0].text, CONTINUE);
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    assert!(lock(&rig.host.releases).is_empty());
    tick(&rig);
    assert_eq!(fake.sent().len(), 1);
    assert_eq!(rig.state_of("cli-claude-00000001"), "stalled");

    *lock(&rig.host.fail_release) = false;
    advance_tick(&rig, SILENT_S);
    assert_eq!(fake.sent().len(), 1, "released without a second reminder");
    assert_eq!(
        *lock(&rig.host.releases),
        [(session("cli-claude-00000001"), ticket_id("T.1"))]
    );
}

/// A rig whose one worker holds `T.1`, waits on a background `ignite test` that started now, and
/// has just started the test's step `step`, or reported none.
fn waiting_on_test(command: &str, step: Option<&str>) -> (super::tests::Rig, Arc<FakeCliPool>) {
    let rig = rig(&["cli-claude-00000001"]);
    let fake = cli(&rig, 1);
    rig.hold("cli-claude-00000001", "T.1");
    let now = rig.clock.now();
    lock(&rig.host.commands).insert(
        session("cli-claude-00000001"),
        SessionCommand {
            command: command.to_owned(),
            since: now,
            running: true,
        },
    );
    let verb = |name: &str| RunningVerb {
        verb: name.to_owned(),
        ticket: Some(ticket_id("T.1")),
        handle: None,
        started: now,
        step: step.map(|s| (s.to_owned(), now)),
        build_wait: None,
        admission_waits: Vec::new(),
        run_limit: None,
    };
    let mut verbs = vec![verb("test")];
    if command.starts_with("land") {
        verbs.push(verb("land"));
    }
    lock(&rig.host.verbs).insert(session("cli-claude-00000001"), verbs);
    tick(&rig);
    (rig, fake)
}

#[test]
fn an_idle_worker_with_a_stuck_step_gets_one_message_and_is_released_15_minutes_later() {
    let (rig, fake) = waiting_on_test("wait L-1", Some("listing family b3d-interface"));
    advance_tick(&rig, STUCK_STEP_S - 60.0);
    assert!(fake.sent().is_empty() && lock(&rig.host.releases).is_empty());
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    advance_tick(&rig, 60.0);
    let sent = fake.sent();
    let prompt = &sent[0].text;
    for part in [
        "`ignite test` has run for 30 min",
        "\"listing family b3d-interface\" for 30 min",
        "make it a dependency of this one",
        "ignite justiciar",
    ] {
        assert!(prompt.contains(part), "{part} missing from: {prompt}");
    }
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S - 60.0);
    assert_eq!(fake.sent().len(), 1);
    assert!(lock(&rig.host.releases).is_empty());
    advance_tick(&rig, 60.0);
    assert_eq!(fake.sent().len(), 1);
    assert_eq!(
        *lock(&rig.host.releases),
        [(session("cli-claude-00000001"), ticket_id("T.1"))]
    );
}

fn waiting_on_detached(
    verb: &str,
    step: Option<&str>,
) -> (super::tests::Rig, Arc<FakeCliPool>, SessionId) {
    let (rig, fake) = waiting_on_test(verb, step);
    let worker = session("cli-claude-00000001");
    fake.set_check(&worker, SessionCheck::WaitingForVerb);
    lock(&rig.host.commands).get_mut(&worker).unwrap().running = false;
    lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].verb = verb.to_owned();
    rig.headless_dispatch
        .note_turn_end(&worker, true, rig.clock.now());
    (rig, fake, worker)
}

fn advance_tick(rig: &super::tests::Rig, seconds: f64) {
    rig.clock.advance(seconds);
    tick(rig);
}

fn advance_step(rig: &super::tests::Rig, worker: &SessionId, seconds: f64, step: String) {
    rig.clock.advance(seconds);
    lock(&rig.host.verbs).get_mut(worker).unwrap()[0].step = Some((step, rig.clock.now()));
    tick(rig);
}

#[test]
fn a_check_with_a_recent_step_keeps_its_ticket_past_the_command_limit() {
    let (rig, fake, worker) = waiting_on_detached("check", Some("building tests"));
    advance_tick(&rig, STUCK_STEP_S);
    assert_eq!(rig.state_of("cli-claude-00000001"), "stalled");

    rig.clock.advance(IDLE_AFTER_MESSAGE_S - 60.0);
    lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].step =
        Some(("listing family script".to_owned(), rig.clock.now()));
    advance_tick(&rig, 60.0);
    assert_eq!(rig.state_of("cli-claude-00000001"), "working");
    assert!(lock(&rig.host.releases).is_empty());

    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    assert!(fake.sent().is_empty());
    assert!(lock(&rig.host.releases).is_empty());

    advance_tick(&rig, STUCK_STEP_S - IDLE_AFTER_MESSAGE_S - 60.0);
    assert_eq!(rig.state_of("cli-claude-00000001"), "stalled");
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);
}

#[test]
fn a_check_keeps_its_ticket_while_its_blocking_build_progresses() {
    let (rig, fake) = waiting_on_test("check", Some("building lint in tree-01"));
    let worker = session("cli-claude-00000001");
    fake.set_check(&worker, SessionCheck::WaitingForVerb);
    lock(&rig.host.commands).get_mut(&worker).unwrap().running = false;
    let blocker = "the build of tests in tree-01 (ignite check C-2) to finish before building lint";
    {
        let mut verbs = lock(&rig.host.verbs);
        let verb = &mut verbs.get_mut(&worker).unwrap()[0];
        verb.verb = "check".to_owned();
        verb.build_wait = Some((blocker.to_owned(), rig.clock.now()));
    }
    rig.headless_dispatch
        .note_turn_end(&worker, true, rig.clock.now());
    for _ in 0..3 {
        rig.clock.advance(STUCK_STEP_S - 60.0);
        lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].build_wait =
            Some((blocker.to_owned(), rig.clock.now()));
        tick(&rig);
        assert_eq!(rig.state_of("cli-claude-00000001"), "working");
        assert!(lock(&rig.host.releases).is_empty());
    }

    // A build that stalls or disappears while its reservation remains stops renewing
    // this timestamp. Even a new step from the waiter does not extend the deadline.
    rig.clock.advance(STUCK_STEP_S - 60.0);
    lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].step =
        Some(("listing more checks".to_owned(), rig.clock.now()));
    tick(&rig);
    assert_eq!(rig.state_of("cli-claude-00000001"), "working");
    rig.clock.advance(60.0);
    tick(&rig);
    assert_eq!(rig.state_of("cli-claude-00000001"), "stalled");
    assert!(lock(&rig.host.releases).is_empty());

    rig.clock.advance(IDLE_AFTER_MESSAGE_S);
    tick(&rig);
    assert_eq!(
        lock(&rig.host.releases).as_slice(),
        [(worker, ticket_id("T.1"))]
    );
    let reasons = lock(&rig.host.release_reasons);
    let (reason, cause) = &reasons[0];
    assert_eq!(*cause, ReleaseCause::TakenBack);
    assert!(reason.contains(blocker), "{reason}");
    assert!(reason.contains("no progress for 45 min"), "{reason}");
}

#[test]
fn the_watchdog_follows_the_managed_run_blocking_tree_cleanup() {
    use std::fs;
    use std::time::Duration;

    use crate::steps::{Kind, Steps, Work};
    use crate::trees::tests::Fixture;

    let (rig, fake) = waiting_on_test("test", Some("building tests in tree-01"));
    let worker = session("cli-claude-00000001");
    fake.set_check(&worker, SessionCheck::WaitingForVerb);
    lock(&rig.host.commands).get_mut(&worker).unwrap().running = false;
    rig.headless_dispatch
        .note_turn_end(&worker, true, rig.clock.now());

    let fixture = Fixture::new(1, 1);
    let lease = fixture.lease("T.1", false);
    let output = lease.path.join("out/compiled");
    fs::create_dir_all(output.parent().unwrap()).unwrap();
    fs::write(&output, "larger than the build ceiling").unwrap();
    let progress = fixture.repo.join("progress.txt");
    let (run, gate) = hold_tree_with_run(&fixture, &lease, &progress);

    let steps = Steps::new(rig.clock.clone());
    let waiter = steps.begin(Kind::Verb("test".to_owned()), Work::default());
    let waits = waiter.subscribe();
    let cleanup = {
        let (trees, waiter) = (fixture.trees.clone(), waiter.clone());
        std::thread::spawn(move || {
            let _entered = waiter.enter();
            trees.prepare_build(
                &lease.tree,
                10,
                0,
                &crate::build::NativeRoom,
                &crate::steps::stop_requested,
            )
        })
    };
    let waiting = waits.recv_timeout(Duration::from_secs(15)).unwrap();
    assert!(waiting.contains("ignite run R-1"), "{waiting}");
    assert!(
        waiting.contains("before cleaning build outputs in tree-01"),
        "{waiting}"
    );
    assert!(output.is_file());
    let refresh = || {
        let (what, at) = waiter.build_wait().unwrap();
        lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].build_wait = Some((what, at));
        at
    };
    assert_eq!(refresh(), rig.clock.now());
    // Rewriting a progress file with a new line of the same length still advances the run.
    for line in ["game 1", "game 2"] {
        rig.clock.advance(STUCK_STEP_S - 60.0);
        fs::write(&progress, line).unwrap();
        assert_eq!(refresh(), rig.clock.now());
        tick(&rig);
        assert_eq!(rig.state_of(worker.as_str()), "working");
    }

    let last_progress = rig.clock.now();
    rig.clock.advance(STUCK_STEP_S - 60.0);
    assert_eq!(refresh(), last_progress);
    tick(&rig);
    assert_eq!(rig.state_of(worker.as_str()), "working");
    rig.clock.advance(60.0);
    tick(&rig);
    assert_eq!(rig.state_of(worker.as_str()), "stalled");
    assert!(lock(&rig.host.releases).is_empty());
    rig.clock.advance(IDLE_AFTER_MESSAGE_S);
    tick(&rig);
    let reasons = lock(&rig.host.release_reasons);
    let (reason, cause) = &reasons[0];
    assert_eq!(*cause, ReleaseCause::TakenBack);
    assert!(reason.contains("ignite run R-1"), "{reason}");
    assert!(reason.contains("no progress for 45 min"), "{reason}");

    gate.release();
    assert_eq!(run.wait().exit, Some(0));
    cleanup.join().unwrap().unwrap();
    assert!(waiter.build_wait().is_none());
    assert!(!output.exists());
}

fn hold_tree_with_run(
    fixture: &crate::trees::tests::Fixture,
    lease: &crate::trees::TreeLease,
    progress: &std::path::Path,
) -> (crate::supervise::Started, crate::test_process::ChildGate) {
    use ignite_core::protocol::Class;
    use ignite_core::traits::CommandSpec;

    use crate::supervise::{PROGRESS_ENV, SupervisedLauncher};
    use crate::test_process::ChildGate;

    let mut role = vec![
        std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned(),
        "--exact".to_owned(),
        "dispatchd::stall_tests::cleanup_command_process".to_owned(),
        "--ignored".to_owned(),
        "--nocapture".to_owned(),
        "--".to_owned(),
    ];
    let launcher = SupervisedLauncher::with_command(role.clone(), fixture.repo.join("runs"));
    launcher.attach_trees(&fixture.trees);
    let gate = ChildGate::new();
    role.push(gate.address().to_string());
    let run = launcher
        .start(
            &CommandSpec {
                args: role,
                cwd: lease.path.clone(),
                env: vec![
                    (crate::adopt::HANDLE_VARIABLE.to_owned(), "R-1".to_owned()),
                    (
                        PROGRESS_ENV.to_owned(),
                        progress.to_string_lossy().into_owned(),
                    ),
                ],
                class: Class::Agent,
                cores: 1,
                resources: Vec::new(),
                grows: false,
                tree: Some(lease.tree.clone()),
                ticket: None,
                hang_limit_s: None,
                reserve: None,
            },
            Vec::new(),
            0.0,
        )
        .unwrap();
    gate.wait_started();
    (run, gate)
}

#[test]
fn a_finished_command_gives_the_resumed_worker_a_new_silence_period() {
    let (rig, fake) = waiting_on_test("check", None);
    let worker = session("cli-claude-00000001");
    fake.set_check(&worker, SessionCheck::WaitingForVerb);
    rig.clock.advance(STUCK_COMMAND_S);
    tick(&rig);
    assert!(fake.sent().is_empty());

    lock(&rig.host.verbs).remove(&worker);
    let previous = lock(&rig.host.commands).remove(&worker).unwrap();
    lock(&rig.host.quiet).insert(worker.clone(), previous.since);
    fake.set_check(&worker, SessionCheck::Idle);
    rig.clock.advance(IDLE_AFTER_MESSAGE_S);
    tick(&rig);
    assert!(fake.sent().is_empty());
    assert!(lock(&rig.host.releases).is_empty());
}

#[test]
fn a_command_without_steps_is_stuck_after_45_minutes_and_a_running_worker_is_left_alone() {
    let (rig, fake) = waiting_on_test("wait L-1", None);
    rig.clock.advance(STUCK_COMMAND_S - 60.0);
    tick(&rig);
    assert!(fake.sent().is_empty());
    assert!(lock(&rig.host.releases).is_empty());
    rig.clock.advance(60.0);
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Running);
    tick(&rig);
    rig.clock.advance(60.0);
    tick(&rig);
    assert!(fake.sent().is_empty());
    assert!(lock(&rig.host.releases).is_empty());
    rig.clock.advance(SILENT_S - 60.0);
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    tick(&rig);
    assert_eq!(fake.sent().len(), 1);
    assert!(lock(&rig.host.releases).is_empty());
}

#[test]
fn a_worker_that_is_landing_is_never_checked_for_a_stuck_command() {
    let (rig, fake) = waiting_on_test("land", Some("waiting for tip verification"));
    rig.clock.advance(2.0 * STUCK_COMMAND_S);
    tick(&rig);
    assert!(fake.sent().is_empty());
    assert!(lock(&rig.host.releases).is_empty());
}

/// A rig whose one idle worker holds `T.1` and waits on an `ignite run` that started now,
/// declaring `declared` seconds with `--hang-limit` and reporting `step`.
fn waiting_on_run(
    declared: Option<u64>,
    step: Option<&str>,
) -> (super::tests::Rig, Arc<FakeCliPool>) {
    let rig = rig(&["cli-claude-00000001"]);
    let fake = cli(&rig, 1);
    rig.hold("cli-claude-00000001", "T.1");
    let worker = session("cli-claude-00000001");
    let now = rig.clock.now();
    lock(&rig.host.commands).insert(
        worker.clone(),
        SessionCommand {
            command: "wait R-1".to_owned(),
            since: now,
            running: true,
        },
    );
    report_run(&rig, declared, step);
    tick(&rig);
    (rig, fake)
}

/// Replaces the worker's running `ignite run` with one that reports `step` from now on.
fn report_run(rig: &super::tests::Rig, declared: Option<u64>, step: Option<&str>) {
    let now = rig.clock.now();
    let started = lock(&rig.host.verbs)
        .get(&session("cli-claude-00000001"))
        .and_then(|verbs| verbs.first().map(|verb| verb.started))
        .unwrap_or(now);
    lock(&rig.host.verbs).insert(
        session("cli-claude-00000001"),
        vec![RunningVerb {
            verb: "run".to_owned(),
            ticket: Some(ticket_id("T.1")),
            handle: Some(Handle::new("R-1").unwrap()),
            started,
            step: step.map(|s| (s.to_owned(), now)),
            build_wait: None,
            admission_waits: Vec::new(),
            run_limit: declared.map(RunLimit::Declared),
        }],
    );
}

#[test]
fn a_detached_run_that_keeps_reporting_progress_appears_in_worker_heartbeats() {
    let (rig, fake) = waiting_on_run(Some(8 * 3600), Some("no progress reported yet"));
    let worker = session("cli-claude-00000001");
    let started = rig.clock.now();
    lock(&rig.host.commands).get_mut(&worker).unwrap().running = false;
    rig.headless_dispatch.note_turn_end(&worker, true, started);
    for game in 1..=15 {
        rig.clock.advance(STUCK_STEP_S - 60.0);
        report_run(
            &rig,
            Some(8 * 3600),
            Some(&format!("progress: game {game} of 2000")),
        );
        fake.set_check(&worker, SessionCheck::WaitingForVerb);
        tick(&rig);
        let heartbeat = rig.headless_dispatch.view().unwrap();
        assert_eq!(heartbeat[0].state, "working");
        assert_eq!(heartbeat[0].command.as_deref(), Some("run R-1"));
        assert_eq!(heartbeat[0].command_since, Some(started));
        assert!(heartbeat[0].command_running);
    }
    assert!(fake.sent().is_empty(), "messaged: {:?}", fake.sent());
    assert!(lock(&rig.host.releases).is_empty());

    lock(&rig.host.verbs).remove(&worker);
    let heartbeat = rig.headless_dispatch.view().unwrap();
    assert_eq!(heartbeat[0].state, "working");
    assert_eq!(heartbeat[0].command.as_deref(), Some("wait R-1"));
    assert!(!heartbeat[0].command_running);
}

#[test]
fn a_run_with_a_hang_limit_is_stuck_after_30_minutes_without_new_progress() {
    let (rig, fake) = waiting_on_run(Some(8 * 3600), Some("no progress reported yet"));
    rig.clock.advance(3600.0);
    report_run(&rig, Some(8 * 3600), Some("progress: game 9 of 2000"));
    tick(&rig);
    rig.clock.advance(STUCK_STEP_S - 60.0);
    tick(&rig);
    assert!(fake.sent().is_empty());
    rig.clock.advance(60.0);
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    tick(&rig);
    let sent = fake.sent();
    assert_eq!(sent.len(), 1);
    assert!(
        sent[0]
            .text
            .contains("\"progress: game 9 of 2000\" for 30 min"),
        "{}",
        sent[0].text
    );
    assert!(!sent[0].text.contains("--hang-limit"), "{}", sent[0].text);
    let heartbeat = rig.headless_dispatch.view().unwrap();
    assert_eq!(heartbeat[0].state, "stalled");
    assert!(heartbeat[0].command_running);
}

#[test]
fn a_run_without_a_hang_limit_is_stuck_at_45_minutes_and_told_how_to_declare_one() {
    let (rig, fake) = waiting_on_run(None, Some("progress: game 1 of 2000"));
    rig.clock.advance(STUCK_COMMAND_S - 120.0);
    report_run(&rig, None, Some("progress: game 30 of 2000"));
    tick(&rig);
    assert!(fake.sent().is_empty());
    rig.clock.advance(120.0);
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    tick(&rig);
    let sent = fake.sent();
    assert_eq!(sent.len(), 1);
    for part in [
        "`ignite run` has run for 45 min",
        "ignite run --hang-limit",
        "IGNITE_PROGRESS_FILE",
    ] {
        assert!(
            sent[0].text.contains(part),
            "{part} missing from: {}",
            sent[0].text
        );
    }
    rig.clock.advance(IDLE_AFTER_MESSAGE_S);
    report_run(&rig, None, Some("progress: game 40 of 2000"));
    tick(&rig);
    assert_eq!(lock(&rig.host.releases).len(), 1);
}

fn waiting_on_batch(limit: RunLimit) -> (super::tests::Rig, SessionId) {
    let (rig, fake) = waiting_on_run(None, None);
    let worker = session("cli-claude-00000001");
    fake.set_check(&worker, SessionCheck::WaitingForVerb);
    lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].run_limit = Some(limit);
    (rig, worker)
}

#[test]
fn batch_progress_22_seconds_before_release_clears_the_age_warning() {
    let (rig, worker) = waiting_on_batch(RunLimit::Batch);
    advance_step(&rig, &worker, 40.0 * 60.0, "progress: setup".into());
    advance_tick(&rig, 5.0 * 60.0);
    assert_eq!(rig.state_of(worker.as_str()), "stalled");
    advance_step(
        &rig,
        &worker,
        IDLE_AFTER_MESSAGE_S - 22.0,
        "progress: oracle".into(),
    );
    advance_tick(&rig, 22.0);
    assert!(lock(&rig.host.releases).is_empty());
    assert_eq!(rig.state_of(worker.as_str()), "working");

    // The new step gets its own 30 minutes and the same 15-minute grace period.
    advance_tick(&rig, STUCK_STEP_S - 22.0);
    assert_eq!(rig.state_of(worker.as_str()), "stalled");
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S - 1.0);
    assert!(lock(&rig.host.releases).is_empty());
    advance_tick(&rig, 1.0);
    assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);
}

#[test]
fn repeating_a_batch_line_during_grace_does_not_clear_the_warning() {
    use crate::steps::{Kind, Steps, Work};

    let (rig, worker) = waiting_on_batch(RunLimit::Batch);
    let steps = Steps::new(rig.clock.clone());
    let activity = steps.begin(Kind::Verb("run".into()), Work::default());
    let report = || {
        activity.report(Some("progress: setup"), &[], None, None);
        lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].step = activity.timing().1;
        tick(&rig);
    };
    rig.clock.advance(40.0 * 60.0);
    report();
    advance_tick(&rig, 5.0 * 60.0);
    rig.clock.advance(IDLE_AFTER_MESSAGE_S - 22.0);
    report();
    advance_tick(&rig, 22.0);
    assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);
}

#[test]
fn only_progress_from_the_stalled_batch_can_clear_its_age_warning() {
    for step in [None, Some("waiting for cores"), Some("preparing output")] {
        let (rig, worker) = waiting_on_batch(RunLimit::Batch);
        advance_tick(&rig, STUCK_COMMAND_S);
        rig.clock.advance(IDLE_AFTER_MESSAGE_S - 22.0);
        {
            let mut all = lock(&rig.host.verbs);
            let verbs = all.get_mut(&worker).unwrap();
            verbs[0].step = step.map(|s| (s.to_owned(), rig.clock.now()));
            if step == Some("waiting for cores") {
                verbs[0].admission_waits.push("waiting for cores".into());
            }
            verbs.push(RunningVerb {
                handle: Some(Handle::new("R-2").unwrap()),
                step: Some(("progress: game 10".into(), rig.clock.now())),
                ..verbs[0].clone()
            });
        }
        advance_tick(&rig, 22.0);
        assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);
    }
}

#[test]
fn batch_progress_cannot_extend_the_default_or_declared_deadline() {
    for (limit, hours) in [(RunLimit::Batch, 3), (RunLimit::Declared(7200), 2)] {
        let (rig, worker) = waiting_on_batch(limit);
        for step in 1..=hours * 4 {
            advance_step(&rig, &worker, 15.0 * 60.0, format!("progress: game {step}"));
            assert!(lock(&rig.host.releases).is_empty());
        }
        assert_eq!(rig.state_of(worker.as_str()), "stalled");
        advance_step(
            &rig,
            &worker,
            IDLE_AFTER_MESSAGE_S,
            "progress: finishing".into(),
        );
        assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);
    }
}

#[test]
fn a_stuck_run_release_records_the_machine_handle_command_and_step() {
    let (rig, fake) = waiting_on_run(Some(8 * 3600), Some("progress: game 9 of 2000"));
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    rig.clock.advance(STUCK_STEP_S);
    tick(&rig);
    rig.clock.advance(IDLE_AFTER_MESSAGE_S);
    tick(&rig);
    let reasons = lock(&rig.host.release_reasons);
    assert_eq!(reasons.len(), 1);
    let (reason, cause) = &reasons[0];
    assert_eq!(*cause, ReleaseCause::TakenBack);
    for part in ["m-1", "R-1", "ignite run", "game 9 of 2000", "45 min"] {
        assert!(reason.contains(part), "{part} missing from: {reason}");
    }
    assert!(!reason.contains("Subprocess has not started"), "{reason}");
}

#[test]
fn a_stuck_command_without_a_handle_or_step_is_released() {
    let (rig, fake) = waiting_on_test("wait L-1", None);
    fake.set_check(&session("cli-claude-00000001"), SessionCheck::Idle);
    advance_tick(&rig, STUCK_COMMAND_S);
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    let reasons = lock(&rig.host.release_reasons);
    assert_eq!(reasons.len(), 1);
    let (reason, cause) = &reasons[0];
    assert_eq!(*cause, ReleaseCause::TakenBack);
    assert!(
        reason.contains("m-1") && reason.contains("ignite test"),
        "{reason}"
    );
}

#[test]
fn a_rebuild_with_an_advancing_step_keeps_its_ticket_past_the_command_limit() {
    let (rig, _fake, worker) = waiting_on_detached("rebuild", Some("waiting (0/60 min)"));
    for minute in 1..=65 {
        advance_step(&rig, &worker, 60.0, format!("waiting ({minute}/60 min)"));
    }
    assert!(lock(&rig.host.releases).is_empty());
    advance_tick(&rig, STUCK_STEP_S);
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    assert_eq!(lock(&rig.host.releases).len(), 1);
}

#[test]
fn a_nightly_audit_keeps_its_claim_past_an_hour_with_progress_and_recovers_when_stuck() {
    let (rig, _fake, worker) = waiting_on_detached("audit", Some("batch 1 starting"));
    lock(&rig.host.verbs).get_mut(&worker).unwrap()[0].admission_waits =
        vec!["waiting for 4 cores".to_owned()];
    for batch in 1..=4 {
        advance_step(&rig, &worker, 18.0 * 60.0, format!("batch {batch} passed"));
    }
    assert_eq!(rig.state_of("cli-claude-00000001"), "working");
    assert!(lock(&rig.host.releases).is_empty());

    advance_tick(&rig, STUCK_STEP_S);
    assert_eq!(rig.state_of("cli-claude-00000001"), "stalled");
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);
}

#[test]
fn an_audit_without_progress_and_other_verbs_keep_command_limits() {
    let (rig, _fake, worker) = waiting_on_detached("audit", None);
    advance_tick(&rig, STUCK_COMMAND_S);
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);

    let (rig, _fake, worker) = waiting_on_detached("sync", Some("fetching"));
    for step in 1..=3 {
        advance_step(&rig, &worker, 15.0 * 60.0, format!("step {step}"));
    }
    advance_tick(&rig, IDLE_AFTER_MESSAGE_S);
    assert_eq!(*lock(&rig.host.releases), [(worker, ticket_id("T.1"))]);
}
