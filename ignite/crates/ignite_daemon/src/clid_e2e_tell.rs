//! An urgent tell ends a running turn or wakes a worker waiting on a detached run, test or check.
//! Messages precede the interruption notice and the command's result.

use super::messages::Delivery;
use super::*;
use program::Step::{Init, Result as Done, Say, Shell, Wait};

/// The text a worker receives for an urgent tell about the rig's ticket.
const ORDER: &str = "Urgent order about T.1, sent with `ignite tell --now`. Do this before \
                     anything else: stop and land what you have.";

/// A worker in the middle of a plain shell command, with no `ignite` verb running, is the
/// case `ignite tell --now` once missed. The order ends the turn's processes, the shell command
/// with them, and the next turn opens with it.
#[test]
fn cli_e2e_tell_now_ends_a_turn_running_a_shell_command_and_the_next_prompt_opens_with_it() {
    let rig = Rig::new("tell");
    rig.script(1, &[Init, Say("running the tests".to_owned()), Shell, Done]);
    let session = rig.begin();
    // The shell command has reached the gate, so the turn is inside it.
    rig.wait_started(1);
    let delivered = rig.daemon.message(&session, ORDER, true).unwrap();
    assert_eq!(delivered, Delivery::TurnEnded);
    rig.wait_gate_closed(1);
    rig.wait_turn(&session, 1);
    rig.daemon.step().unwrap();
    rig.wait_turn(&session, 2);

    assert_eq!(rig.ends(), vec![TurnEnd::Interrupted]);
    assert_eq!(rig.invocations(), 2);
    let prompt = rig.prompt(2);
    assert!(prompt.starts_with(ORDER), "{prompt}");
    assert_eq!(prompt.matches(ORDER).count(), 1, "{prompt}");
    let conn = Rig::open(&rig.home);
    assert!(
        store::undelivered(&conn, session.as_str())
            .unwrap()
            .is_empty()
    );
}

/// A turn ended from outside (as by hand, with `SIGTERM`) while a message waits resumes with
/// the message first, so "continue" in the note after it does not bury it.
#[test]
fn cli_e2e_a_turn_killed_from_outside_resumes_with_the_waiting_message_first() {
    let rig = Rig::new("killed-told");
    rig.script(1, &[Init, Wait]);
    let session = rig.begin();
    rig.wait_started(1);
    let text = "Message about T.1: rebase before you land.";
    let delivered = rig.daemon.message(&session, text, false).unwrap();
    assert_eq!(delivered, Delivery::Queued);
    find_run(&rig.home, &session, 1).unwrap().end().unwrap();
    rig.wait_turn(&session, 1);
    rig.daemon.step().unwrap();
    rig.wait_turn(&session, 2);

    assert_eq!(rig.ends(), vec![TurnEnd::Interrupted]);
    assert_eq!(rig.prompt(2), format!("{text}\n\n{INTERRUPTED_TEXT}"));
}

/// An urgent message that reaches a turn which has ended but not yet been followed is queued,
/// and the next turn still opens with it.
#[test]
fn cli_e2e_an_order_queued_after_an_outside_kill_opens_the_resumed_turn() {
    let rig = Rig::new("killed-ordered");
    rig.script(1, &[Init, Wait]);
    let session = rig.begin();
    rig.wait_started(1);
    find_run(&rig.home, &session, 1).unwrap().end().unwrap();
    rig.wait_turn(&session, 1);
    rig.daemon.message(&session, ORDER, true).unwrap();
    rig.daemon.step().unwrap();
    rig.wait_turn(&session, 2);

    assert_eq!(rig.ends(), vec![TurnEnd::Interrupted]);
    assert_eq!(rig.prompt(2), format!("{ORDER}\n\n{INTERRUPTED_TEXT}"));
}

/// The server owns the real command and its result. The host exposes the same handle
/// to the CLI loop as a live activity until the test releases the command.
fn waiting(rig: &Rig, verb: &'static str) -> (SessionId, Handle, impl FnOnce()) {
    for n in 1..=3 {
        rig.script(n, &[Init, Wait, Done]);
    }
    let session = rig.begin();
    rig.wait_started(1);
    let (server, handle, finish) = results::detached(rig, &session, verb);
    let database = Arc::new(Mutex::new(Rig::open(&rig.home)));
    *lock(&rig.host.gate) = Some(Gate {
        verb,
        activity_visible: true,
        session: session.clone(),
        handle: handle.clone(),
        started: rig.clock.now(),
        handles: Handles::open(rig.clock.clone(), database.clone()).unwrap(),
        database,
        finish_on_release: false,
    });
    rig.open_gate(1);
    rig.wait_turn(&session, 1);
    rig.daemon.step().unwrap();
    assert_eq!(rig.slot().state, SlotState::WaitingVerb);
    (session, handle.clone(), move || {
        assert!(server.handles().is_running(&handle));
        finish.send(()).unwrap();
        assert_eq!(
            server.handles().wait(&handle, 30, None),
            crate::handles::Waited::Done(Reply::text(Exit::Success, "passed"))
        );
        lock(&rig.host.gate).take();
    })
}

/// Wakes a worker that waits on a detached `verb`, then lets the command finish while the
/// woken turn runs or after it ends. Its result opens exactly one later turn.
fn wakes_and_reports_once(verb: &'static str) {
    for finish_during_turn in [true, false] {
        let rig = Rig::new(&format!("{verb}-{finish_during_turn}"));
        let (session, handle, finish) = waiting(&rig, verb);
        for note in ["first note", "second note"] {
            assert_eq!(
                rig.daemon.message(&session, note, false).unwrap(),
                Delivery::Queued
            );
        }
        rig.daemon.step().unwrap();
        assert_eq!(rig.slot().state, SlotState::WaitingVerb);
        assert_eq!(
            rig.daemon.message(&session, ORDER, true).unwrap(),
            Delivery::WakeQueued
        );
        rig.daemon.step().unwrap();
        rig.wait_started(2);
        let prompt = rig.prompt(2);
        assert!(prompt.starts_with(ORDER), "{prompt}");
        assert_eq!(prompt.matches(ORDER).count(), 1);
        assert!(prompt.contains(&format!("ignite --detach wait {handle}")));
        assert!(prompt.contains(&format!("ignite stop {handle}")));
        assert!(!prompt.contains("finished"), "{prompt}");
        assert!(prompt.ends_with("first note\n\nsecond note"), "{prompt}");

        let end_turn = || {
            rig.open_gate(2);
            rig.wait_turn(&session, 2);
            rig.daemon.step().unwrap();
        };
        if finish_during_turn {
            finish();
            end_turn();
        } else {
            end_turn();
            assert_eq!(rig.slot().state, SlotState::WaitingVerb);
            finish();
            rig.daemon.step().unwrap();
        }
        rig.wait_started(3);
        assert_eq!(
            rig.prompt(3),
            format!("`ignite {verb} {handle}` finished (exit 0).\nCommand output:\n    passed")
        );
        assert_eq!(rig.invocations(), 3);
    }
}

#[test]
fn cli_e2e_an_urgent_tell_wakes_a_worker_and_the_run_result_follows_once() {
    wakes_and_reports_once("run");
}

#[test]
fn cli_e2e_an_urgent_tell_wakes_a_worker_and_the_test_result_follows_once() {
    wakes_and_reports_once("test");
}

#[test]
fn cli_e2e_an_urgent_tell_wakes_a_worker_and_the_check_result_follows_once() {
    wakes_and_reports_once("check");
}

#[test]
fn cli_e2e_a_run_finishing_before_the_wake_shares_the_turn_with_the_tell() {
    let rig = Rig::new("before-wake");
    let (session, handle, finish) = waiting(&rig, "run");
    assert_eq!(
        rig.daemon.message(&session, ORDER, true).unwrap(),
        Delivery::WakeQueued
    );
    finish();
    rig.daemon.step().unwrap();
    rig.wait_started(2);
    assert_eq!(
        rig.prompt(2),
        format!("{ORDER}\n\n`ignite run {handle}` finished (exit 0).\nCommand output:\n    passed")
    );
    rig.open_gate(2);
    rig.wait_turn(&session, 2);
    rig.daemon.step().unwrap();
    rig.wait_started(3);
    assert_eq!(rig.prompt(3), block_text(&TicketId::new(TICKET).unwrap()));
}

#[test]
fn cli_e2e_an_urgent_tell_waits_for_a_detached_landing() {
    let rig = Rig::new("landing-tell");
    let (session, handle, finish) = waiting(&rig, "land");
    assert_eq!(
        rig.daemon.message(&session, ORDER, true).unwrap(),
        Delivery::Landing
    );
    rig.daemon.step().unwrap();
    assert_eq!(rig.slot().state, SlotState::WaitingVerb);
    assert_eq!(rig.invocations(), 1);
    finish();
    rig.daemon.step().unwrap();
    rig.wait_started(2);
    assert_eq!(
        rig.prompt(2),
        format!(
            "{ORDER}\n\n`ignite land {handle}` finished (exit 0).\nCommand output:\n    passed"
        )
    );
}
