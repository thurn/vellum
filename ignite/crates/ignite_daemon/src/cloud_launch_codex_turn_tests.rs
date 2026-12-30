//! How the cloud launcher follows a claimed Codex thread's turn: a running turn's two hours,
//! with or without a start time from the native client, and the progress reports of an attached
//! `ignite` verb; and how it gives back a thread that has not claimed, over the rig of `cloud_launch_codex_tests.rs`.

use super::codex_tests::{Rig, Submit, THREAD};
use super::tests::START;
use super::*;

fn at(seconds: f64) -> Timestamp {
    Timestamp::from_millis(START).plus_seconds(seconds)
}

/// The turn that runs the ticket prompt, as the native client reports it: running since
/// `seconds` after the launch.
fn running_since(seconds: f64) -> CodexTurn {
    CodexTurn::Running {
        started_at: Some(at(seconds)),
    }
}

/// A claimed thread whose shell waits on an attached command posts no transcript. While the
/// native client reports its turn running, it outlives the 30 minutes of silence that wake a
/// Claude session, however often the status is read, until two hours after the turn's
/// provider-reported start. Then the silence rules apply: one wake message, and the ticket back
/// 30 minutes later.
#[test]
fn a_running_turn_holds_its_claim_for_two_hours_from_its_start() {
    let rig = Rig::new("running");
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    *lock(&rig.codex.turn) = Some(running_since(5.0));
    // Rounds every 15 minutes read the status again and again.
    while rig.clock.now() < at(5.0 + 7200.0 - 900.0) {
        rig.clock.advance(900.0);
        rig.launcher.round().unwrap();
    }
    assert_eq!(rig.tried().len(), 1, "no wake message within the window");
    assert!(rig.released().is_empty(), "the claim is kept");
    rig.clock.set(at(5.0 + 7200.0));
    rig.launcher.round().unwrap();
    let tried = rig.tried();
    assert_eq!(tried.len(), 2, "the wake message at the window's end");
    assert!(tried[1].2.contains("attached command"), "{}", tried[1].2);
    rig.clock.advance(1800.0);
    rig.launcher.round().unwrap();
    let released = rig.released();
    assert_eq!(released.len(), 1, "taken back 30 minutes after the wake");
    assert!(
        released[0].reason.contains("wake"),
        "{}",
        released[0].reason
    );
}

/// Without a running turn whose start the launcher can trust, a claimed thread is woken after
/// 30 minutes of silence, as a Claude session is: an idle or completed turn, a running turn
/// that started over two hours ago, and a status that cannot be read.
#[test]
fn a_thread_with_no_fresh_running_turn_follows_the_silence_rules() {
    let cases: [(&str, Option<CodexTurn>, bool); 4] = [
        ("idle", Some(CodexTurn::Idle), false),
        (
            "completed",
            Some(CodexTurn::Completed { summary: None }),
            false,
        ),
        ("stale", Some(running_since(-7200.0)), false),
        ("unread", Some(running_since(5.0)), true),
    ];
    for (name, turn, status_fails) in cases {
        let rig = Rig::new(name);
        rig.reserve();
        rig.launcher.round().unwrap();
        rig.open();
        *lock(&rig.codex.turn) = turn;
        *lock(&rig.codex.status_fails) = status_fails;
        rig.clock.set(at(60.0 + 1799.0));
        rig.launcher.round().unwrap();
        assert_eq!(rig.tried().len(), 1, "{name}: not woken before 30 minutes");
        rig.clock.set(at(60.0 + 1800.0));
        rig.launcher.round().unwrap();
        assert_eq!(rig.tried().len(), 2, "{name}: woken after 30 minutes");
        rig.clock.advance(1800.0);
        rig.launcher.round().unwrap();
        assert_eq!(rig.released().len(), 1, "{name}: given back");
    }
}

/// The hub's view of the claimed thread now holds a progress report from an attached verb at
/// `at`.
fn report_progress(rig: &Rig, at: Timestamp) {
    lock(&rig.hub.status).sessions[0].last_progress = Some(at);
}

/// Codex Cloud reported no start for running turns on 2026-12-07. Such a turn holds its claim
/// for two hours from the round that first saw it running. That moment is saved in the state
/// file, so later reads and a restarted launcher never move it.
#[test]
fn a_running_turn_with_no_reported_start_holds_its_claim_from_when_it_was_first_seen() {
    let rig = Rig::new("unstamped");
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    *lock(&rig.codex.turn) = Some(CodexTurn::Running { started_at: None });
    rig.clock.set(at(300.0));
    rig.launcher.round().unwrap();
    assert_eq!(rig.launcher.followed()[0].running_seen_at, Some(at(300.0)));
    let rig = rig.restarted();
    rig.clock.set(at(300.0));
    while rig.clock.now() < at(300.0 + 7200.0 - 900.0) {
        rig.clock.advance(900.0);
        rig.launcher.round().unwrap();
    }
    assert_eq!(rig.tried().len(), 1, "no wake message within the window");
    assert_eq!(rig.launcher.followed()[0].running_seen_at, Some(at(300.0)));
    rig.clock.set(at(300.0 + 7200.0));
    rig.launcher.round().unwrap();
    assert_eq!(rig.tried().len(), 2, "the wake message at the window's end");
    rig.clock.advance(1800.0);
    rig.launcher.round().unwrap();
    assert_eq!(
        rig.released().len(),
        1,
        "taken back 30 minutes after the wake"
    );
}

/// A turn seen idle between two running reads is a new turn, whose window starts when it is
/// seen running again; a status that cannot be read keeps the saved start.
#[test]
fn a_turn_seen_not_running_clears_its_first_sighting_and_an_unread_status_keeps_it() {
    let rig = Rig::new("sighting");
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    let running = CodexTurn::Running { started_at: None };
    *lock(&rig.codex.turn) = Some(running.clone());
    rig.clock.set(at(120.0));
    rig.launcher.round().unwrap();
    *lock(&rig.codex.status_fails) = true;
    rig.clock.set(at(240.0));
    rig.launcher.round().unwrap();
    assert_eq!(rig.launcher.followed()[0].running_seen_at, Some(at(120.0)));
    *lock(&rig.codex.status_fails) = false;
    *lock(&rig.codex.turn) = Some(CodexTurn::Idle);
    rig.clock.set(at(360.0));
    rig.launcher.round().unwrap();
    assert_eq!(rig.launcher.followed()[0].running_seen_at, None);
    *lock(&rig.codex.turn) = Some(running);
    rig.clock.set(at(480.0));
    rig.launcher.round().unwrap();
    assert_eq!(rig.launcher.followed()[0].running_seen_at, Some(at(480.0)));
}

/// A landing that is still running after its turn's two hours, as on 2026-12-07, keeps its
/// claim while its verb reports progress. When the reports stop, as when the verb ended or its
/// container died, the silence rules wake the thread 30 minutes after the last one and give
/// the ticket back 30 minutes after that.
#[test]
fn an_attached_verb_reporting_progress_holds_its_claim_past_two_hours_until_it_goes_stale() {
    let rig = Rig::new("progress");
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    *lock(&rig.codex.turn) = Some(running_since(5.0));
    // Rounds every 15 minutes, with a report from the verb five minutes before each.
    while rig.clock.now() < at(5.0 + 7200.0 + 3600.0) {
        rig.clock.advance(900.0);
        report_progress(&rig, rig.clock.now().plus_seconds(-300.0));
        rig.launcher.round().unwrap();
    }
    assert_eq!(
        rig.tried().len(),
        1,
        "no wake message while the verb reports"
    );
    assert!(
        rig.released().is_empty(),
        "the claim is kept past two hours"
    );
    let last = rig.clock.now().plus_seconds(-300.0);
    rig.clock.set(last.plus_seconds(1799.0));
    rig.launcher.round().unwrap();
    assert_eq!(
        rig.tried().len(),
        1,
        "a report under 30 minutes old wakes nothing"
    );
    rig.clock.set(last.plus_seconds(1800.0));
    rig.launcher.round().unwrap();
    assert_eq!(rig.tried().len(), 2, "a stale report: the wake message");
    rig.clock.set(last.plus_seconds(3600.0));
    rig.launcher.round().unwrap();
    let released = rig.released();
    assert_eq!(released.len(), 1, "taken back 30 minutes after the wake");
    assert!(
        released[0].reason.contains("wake"),
        "{}",
        released[0].reason
    );
}

/// A claimed thread whose turn is still running, and silent, two hours after it started, and
/// which refused the wake message sent then.
fn refused_wake(name: &str) -> Rig {
    let rig = Rig::new(name);
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    *lock(&rig.codex.turn) = Some(running_since(5.0));
    rig.submits(&[Submit::FailUnknown, Submit::FailUnknown]);
    rig.clock.set(at(5.0 + 7200.0));
    rig.launcher.round().unwrap();
    assert_eq!(rig.tried().len(), 3, "the prompt, the wake and its retry");
    rig
}

/// The ticket prompt never joins a turn that is running, and a wake message does.
#[test]
fn a_silent_running_turn_that_refuses_the_wake_loses_its_ticket_30_minutes_later() {
    let rig = refused_wake("refused-wake");
    assert_eq!(
        *lock(&rig.codex.modes),
        [
            SubmitMode::StartIfIdle,
            SubmitMode::Steer,
            SubmitMode::Steer
        ]
    );
    rig.clock.advance(1799.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.tried().len(), 3, "the refused wake is not sent again");
    assert!(rig.released().is_empty());
    rig.clock.advance(1.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.released().len(), 1);
}

#[test]
fn a_running_turn_that_refuses_the_wake_and_reports_progress_keeps_its_ticket() {
    let rig = refused_wake("refused-wake-progress");
    rig.clock.advance(1200.0);
    report_progress(&rig, rig.clock.now());
    rig.clock.advance(600.0);
    rig.launcher.round().unwrap();
    rig.clock.advance(1199.0);
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    assert_eq!(rig.tried().len(), 3, "no wake 30 minutes after the report");
}

/// Launches a ticket whose worker has not been heard from: the hub holds only the reservation.
fn launched_unclaimed(name: &str) -> Rig {
    let rig = Rig::new(name);
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    let mut status = lock(&rig.hub.status);
    status.sessions[0].session = None;
    status.sessions[0].last_post = None;
    drop(status);
    rig
}

#[test]
fn setup_progress_keeps_a_claim_before_the_checkout_reports_its_tree() {
    let rig = launched_unclaimed("slow-checkout");
    lock(&rig.hub.status).sessions[0].contacted_at = Some(at(60.0));
    for report in 1..=15 {
        rig.clock.set(at(60.0 + 300.0 * f64::from(report)));
        report_progress(&rig, rig.clock.now());
        rig.launcher.round().unwrap();
    }
    assert!(rig.released().is_empty());
    assert_eq!(rig.tried().len(), 1);
    assert!(rig.launcher.followed()[0].claimed);
}

/// A thread whose setup failed, which the native client reports as a failed turn, gives its
/// ticket back in the round that reads it, once.
#[test]
fn a_setup_that_fails_before_first_contact_releases_once_with_its_stage() {
    for (name, detail, expected) in [
        (
            "failed-setup-legacy",
            "turn failed in Codex Cloud",
            "turn failed in Codex Cloud (legacy adapter report without a category)",
        ),
        (
            "failed-setup-tool-started",
            "turn failed in Codex Cloud (no provider error details, tool started)",
            "turn failed in Codex Cloud (no provider error details, tool started)",
        ),
        (
            "failed-setup-categorized",
            "turn failed in Codex Cloud (rate limit reached)",
            "turn failed in Codex Cloud (rate limit reached)",
        ),
        (
            "failed-setup-no-detail",
            "turn interrupted (no provider error details)",
            "turn interrupted (no provider error details)",
        ),
        (
            "failed-setup-legacy-interrupted",
            "turn interrupted",
            "turn interrupted (legacy adapter report without a category)",
        ),
        (
            "failed-setup-provider-text",
            "turn failed in Codex Cloud: private provider text",
            "unrecognized adapter failure reason",
        ),
    ] {
        let rig = launched_unclaimed(name);
        *lock(&rig.codex.turn) = Some(CodexTurn::Failed {
            reason: detail.to_owned(),
        });
        for _ in 0..3 {
            rig.clock.advance(15.0);
            rig.launcher.round().unwrap();
        }
        let released = rig.released();
        assert_eq!(released.len(), 1);
        let release = &released[0];
        assert!(release.reservation_only);
        assert!(release.saved.is_none());
        let reason = &release.reason;
        assert!(reason.contains(expected), "{reason}");
        assert!(!reason.contains("private provider text"), "{reason}");
        assert!(
            reason.contains("Ignite command outcome is unknown"),
            "{reason}"
        );
        assert!(
            reason.contains("last confirmed stage: prompt delivery"),
            "{reason}"
        );
        assert!(rig.launcher.followed().is_empty());
    }
}

#[test]
fn a_claim_racing_a_failed_turns_release_keeps_the_ticket() {
    let rig = launched_unclaimed("failed-race");
    *lock(&rig.codex.turn) = Some(CodexTurn::Failed {
        reason: "turn interrupted".to_owned(),
    });
    *lock(&rig.codex.claims_on_status) = Some(rig.hub.clone());
    rig.clock.advance(15.0);
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    assert!(rig.launcher.followed()[0].claimed);
}

#[test]
fn a_failed_turn_after_checkout_requests_a_guarded_handoff() {
    for (name, progress, detail, expected) in [
        (
            "failed-with-progress",
            Some(at(90.0)),
            "turn failed in Codex Cloud (context limit exceeded, tool completed)",
            "turn failed in Codex Cloud (context limit exceeded, tool completed)",
        ),
        (
            "failed-without-progress",
            None,
            "turn failed in Codex Cloud (context limit exceeded, private provider text igcw_deadbeef)",
            "unrecognized adapter failure reason",
        ),
    ] {
        let rig = Rig::new(name);
        rig.reserve();
        rig.launcher.round().unwrap();
        rig.open();
        lock(&rig.hub.status).sessions[0].last_progress = progress;
        let observed = lock(&rig.hub.status).sessions[0].clone();
        *lock(&rig.codex.turn) = Some(CodexTurn::Failed {
            reason: detail.to_owned(),
        });
        rig.clock.set(at(120.0));
        for _ in 0..2 {
            rig.launcher.round().unwrap();
        }
        let released = rig.released();
        assert_eq!(released.len(), 1, "{name}");
        let release = &released[0];
        assert!(!release.reservation_only);
        assert_eq!(release.observed.as_ref(), Some(&observed));
        assert!(
            release
                .saved
                .as_ref()
                .unwrap()
                .ends_with(observed.ticket.as_str())
        );
        let reason = &release.reason;
        assert!(reason.contains(expected), "{reason}");
        assert!(!reason.contains("private provider text"), "{reason}");
        assert!(!reason.contains("deadbeef"), "{reason}");
        assert!(!reason.contains("was saved"), "{reason}");
        assert!(rig.launcher.followed().is_empty());
        assert_eq!(rig.tried().len(), 1, "only the original prompt was sent");
    }
}

#[test]
fn a_refused_failed_turn_release_rereads_the_provider_before_acting_again() {
    let rig = Rig::new("failure-refused");
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    *lock(&rig.hub.refuse_release) = true;
    *lock(&rig.codex.turn) = Some(CodexTurn::Failed {
        reason: "turn interrupted".to_owned(),
    });
    rig.clock.set(at(120.0));
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    assert_eq!(rig.launcher.followed().len(), 1);

    *lock(&rig.hub.refuse_release) = false;
    *lock(&rig.codex.turn) = Some(running_since(120.0));
    report_progress(&rig, at(125.0));
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    assert_eq!(rig.launcher.followed().len(), 1);
    assert_eq!(rig.tried().len(), 1);
}

/// A timeout says how far the launch got and what Codex last reported: a running turn, so
/// setup never finished or the worker never reached the hub; no turn at all; or nothing
/// readable.
#[test]
fn a_timeout_reports_the_last_verified_stage_and_the_turns_status() {
    let cases = [
        (
            "timeout-running",
            Some(running_since(5.0)),
            "still running",
            "Codex turn start, 0m 5s",
        ),
        (
            "timeout-idle",
            Some(CodexTurn::Idle),
            "listed no turn",
            "prompt delivery",
        ),
        (
            "timeout-unread",
            None,
            "could not be read",
            "prompt delivery",
        ),
    ];
    for (name, turn, status, stage) in cases {
        let rig = launched_unclaimed(name);
        *lock(&rig.codex.status_fails) = turn.is_none();
        *lock(&rig.codex.turn) = turn;
        rig.clock.advance(1799.0);
        rig.launcher.round().unwrap();
        assert!(rig.released().is_empty(), "{name}");
        rig.clock.advance(1.0);
        rig.launcher.round().unwrap();
        let released = rig.released();
        assert_eq!(released.len(), 1, "{name}");
        let reason = &released[0].reason;
        assert!(reason.contains(status), "{name}: {reason}");
        let stage = format!("last confirmed stage: {stage}");
        assert!(reason.contains(&stage), "{name}: {reason}");
    }
}

/// A setup that takes 28 of the 30 minutes keeps its ticket, and the time its turn was first
/// read as running stays where it was.
#[test]
fn a_slow_successful_start_keeps_its_ticket() {
    let rig = launched_unclaimed("slow-start");
    *lock(&rig.codex.turn) = Some(CodexTurn::Running { started_at: None });
    rig.clock.set(at(120.0));
    rig.launcher.round().unwrap();
    rig.clock.set(at(1680.0));
    rig.launcher.round().unwrap();
    rig.open();
    rig.clock.set(at(1800.0));
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    let followed = rig.launcher.followed();
    assert!(followed[0].claimed);
    assert_eq!(followed[0].launch.as_ref().unwrap().turn_s, Some(120.0));
}

/// A claim and a running turn do not stand in for the provider's start: only a start the
/// provider reports reaches the hub, once.
#[test]
fn only_a_reported_turn_start_reaches_the_hub_once() {
    let rig = Rig::new("provider-start");
    rig.reserve();
    rig.launcher.round().unwrap();
    rig.open();
    rig.launcher.round().unwrap();
    assert!(lock(&rig.hub.starts).is_empty(), "no start was reported");

    let started_at = Timestamp::from_millis(START).plus_seconds(20.0);
    *lock(&rig.codex.turn) = Some(CodexTurn::Running {
        started_at: Some(started_at),
    });
    for _ in 0..2 {
        rig.clock.advance(15.0);
        rig.launcher.round().unwrap();
    }
    let starts = lock(&rig.hub.starts).clone();
    assert_eq!(starts.len(), 1);
    assert_eq!(
        (&starts[0].session, starts[0].started_at),
        (&CloudSessionId::new(THREAD).unwrap(), started_at)
    );
}
