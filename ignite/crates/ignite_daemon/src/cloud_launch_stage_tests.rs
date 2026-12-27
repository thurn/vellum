//! The stages of a cloud launch, over the launcher rig of `cloud_launch_tests.rs`: a give-back
//! before the worker's first contact names the last stage the launch reached and how long after
//! the reservation, the timings survive a restart, a slot given back is filled again, and a
//! worker that claims late keeps its session.

use serde_json::json;

use ignite_core::time::Timestamp;

use super::tests::{CONFIG, LAUNCH_OUTPUT, Rig, SESSION, START, TICKET};
use super::*;
use ignite_core::cli::cloud::wake_text;

fn times(contact_s: Option<f64>) -> LaunchTimes {
    LaunchTimes {
        reserved_at: Timestamp::from_millis(START),
        routine_s: Some(0.0),
        prompt_s: Some(0.0),
        turn_s: None,
        provider_started_at: None,
        contact_s,
    }
}

#[test]
fn cloud_launch_e2e_a_missing_first_post_names_the_last_stage_and_the_slot_refills() {
    let rig = Rig::launched("stage-silent");
    rig.open(None, None);
    assert_eq!(rig.launcher.followed()[0].launch, Some(times(None)));

    // The timings are kept in the state file, so a restarted daemon reports them.
    rig.clock.advance(900.0);
    rig.launcher.round().unwrap();
    let rig = rig.restart();
    assert_eq!(rig.launcher.followed()[0].launch, Some(times(None)));
    rig.clock.advance(900.0);
    rig.launcher.round().unwrap();
    let released = rig.released();
    assert_eq!(released.len(), 1);
    assert_eq!(
        released[0].reason,
        "the cloud session posted nothing within 30 minutes of its prompt (last confirmed \
         stage: prompt delivery, 0m 0s after the reservation; given back 30m 0s after it)"
    );
    assert!(rig.launcher.followed().is_empty());

    // The slot is filled again once the pre-claim backoff has passed.
    rig.clock.advance(120.0);
    rig.reserve();
    rig.script(3, LAUNCH_OUTPUT, 0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.launcher.followed().len(), 1);
    assert_eq!(rig.released().len(), 1);
}

/// A prompt that cannot be sent is a terminal failure: the ticket goes back in the same round
/// instead of holding the slot until the 30-minute deadline.
#[test]
fn cloud_launch_e2e_a_terminal_launch_failure_returns_the_slot_at_once() {
    let rig = Rig::new("stage-terminal");
    rig.store_routine();
    rig.reserve();
    rig.script(1, LAUNCH_OUTPUT, 0);
    rig.script(2, "", 1);
    assert_eq!(rig.launcher.round().unwrap(), None);
    let released = rig.released();
    assert_eq!(released.len(), 1);
    let reason = &released[0].reason;
    assert!(
        reason.starts_with("the ticket prompt did not reach"),
        "{reason}"
    );
    assert!(
        reason.ends_with(
            "(last confirmed stage: routine launch, 0m 0s after the reservation; given back \
             0m 0s after it)"
        ),
        "{reason}"
    );
    assert!(rig.launcher.followed().is_empty());

    // The next round after the launch backoff fills the slot.
    rig.clock.advance(60.0);
    rig.reserve();
    rig.script(3, LAUNCH_OUTPUT, 0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.invocations(), 4);
    assert_eq!(rig.launcher.followed().len(), 1);
}

/// A worker that claims after 28 minutes is slow, not stalled: its session stays, and the time
/// of its first contact is kept.
#[test]
fn cloud_launch_e2e_a_late_claim_keeps_the_session_and_records_first_contact() {
    let rig = Rig::launched("stage-late");
    rig.open(None, None);
    rig.clock.advance(1500.0);
    rig.launcher.round().unwrap();
    rig.open(Some(1700.0), Some(1710.0));
    rig.clock.advance(300.0);
    rig.launcher.round().unwrap();
    let rig = rig.restart();
    rig.clock.advance(1500.0);
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    let followed = rig.launcher.followed();
    assert_eq!(followed.len(), 1);
    assert!(followed[0].claimed);
    assert_eq!(followed[0].launch, Some(times(Some(1700.0))));
}

#[test]
fn cloud_launch_e2e_a_reply_that_is_not_a_session_id_gives_the_ticket_back_unprompted() {
    let rig = Rig::new("invalid");
    rig.store_routine();
    rig.reserve();
    let reply = json!({"type": "result", "subtype": "success", "is_error": false,
                       "result": "Started cse_013PYaBcF7nERGmV4xH7a2vX for you"});
    rig.script(1, &format!("{reply}\n"), 0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.invocations(), 1, "no prompt was sent");
    let released = rig.released();
    assert_eq!(released.len(), 1);
    let reason = &released[0].reason;
    assert!(reason.contains("not a cloud session ID"), "{reason}");
    assert!(
        reason.ends_with("(last confirmed stage: reservation; given back 0m 0s after it)"),
        "{reason}"
    );
    assert!(lock(&rig.hub.registered).is_empty());
}

#[test]
fn cloud_launch_e2e_a_session_with_no_tree_is_given_back_though_it_answers() {
    let rig = Rig::launched("no-tree");
    let contacted = Timestamp::from_millis(START).plus_seconds(30.0);
    // The hub names no session until `ignite start` records its tree.
    let answer = |seconds: f64| {
        rig.open(None, Some(seconds));
        lock(&rig.hub.status).sessions[0].contacted_at = Some(contacted);
    };
    answer(60.0);
    rig.clock.advance(30.0 + 1800.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.stdin(3), wake_text(TICKET));
    answer(1890.0);
    rig.clock.advance(1800.0);
    rig.launcher.round().unwrap();
    let released = rig.released();
    assert_eq!(released.len(), 1);
    assert_eq!(released[0].session, Some(Rig::session()));
    assert!(
        released[0].reason.contains("never leased"),
        "{}",
        released[0].reason
    );
    assert!(rig.launcher.followed().is_empty());
}

#[test]
fn cloud_launch_e2e_a_session_that_never_posts_is_given_back_after_thirty_minutes() {
    let rig = Rig::launched("silent");
    rig.open(None, None);
    rig.clock.advance(1799.0);
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    rig.clock.advance(1.0);
    rig.launcher.round().unwrap();
    let released = rig.released();
    assert_eq!(released.len(), 1);
    assert!(
        released[0].reason.contains("30 minutes"),
        "{}",
        released[0].reason
    );
    // A ticket the hub no longer counts as open is forgotten without a release.
    let rig = Rig::launched("ended");
    lock(&rig.hub.status).sessions.clear();
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    assert!(rig.launcher.followed().is_empty());
}

#[test]
fn cloud_launch_e2e_claude_preclaim_timeout_backs_off_and_clears_on_claim() {
    let rig = Rig::launched("claude-preclaim");
    rig.open(None, None);
    rig.clock.advance(1800.0);
    let note = rig.launcher.round().unwrap().unwrap();
    assert!(
        note.contains("claude in pre-claim backoff (1 consecutive failures"),
        "{note}"
    );
    assert_eq!(rig.released().len(), 1);
    // Still suppressed before 120s elapses, then retries and clears once the session claims.
    rig.clock.advance(60.0);
    assert!(
        rig.launcher
            .round()
            .unwrap()
            .unwrap()
            .contains("pre-claim backoff")
    );
    rig.clock.advance(60.0);
    rig.reserve();
    rig.script(3, LAUNCH_OUTPUT, 0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.launcher.followed().len(), 1);
    rig.open(Some(1930.0), Some(1935.0));
    let note = rig.launcher.round().unwrap().unwrap();
    assert!(!note.contains("pre-claim"), "{note}");
}

#[test]
fn cloud_launch_e2e_a_stalled_session_is_woken_once_then_its_ticket_taken_back() {
    let rig = Rig::launched("stall");
    rig.open(Some(30.0), Some(60.0));
    rig.clock.advance(60.0 + 1799.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.invocations(), 2);
    rig.clock.advance(1.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.invocations(), 3);
    assert_eq!(rig.args(3), ["-p", "--cloud", SESSION]);
    assert_eq!(rig.stdin(3), wake_text(TICKET));

    rig.clock.advance(1799.0);
    rig.launcher.round().unwrap();
    assert!(rig.released().is_empty());
    rig.clock.advance(1.0);
    rig.launcher.round().unwrap();
    assert_eq!(rig.invocations(), 3, "one wake message only");
    let released = rig.released();
    assert_eq!(released.len(), 1);
    assert_eq!(released[0].session, Some(Rig::session()));
    // The give-back names the ticket's saved-work ref, which the hub records when the session
    // sent its committed work there.
    let prefix = Config::parse("ignite.toml", CONFIG).unwrap();
    let saved = format!("{}{TICKET}", prefix.repository.saved_prefix());
    assert_eq!(released[0].saved.as_deref(), Some(saved.as_str()));
    assert!(
        released[0].reason.contains("wake"),
        "{}",
        released[0].reason
    );
    assert!(rig.launcher.followed().is_empty());
}

/// A Claude session has no turn status, so its timeout names only its stages.
#[test]
fn cloud_launch_e2e_a_claude_timeout_names_no_turn_status() {
    let rig = Rig::launched("stage-no-turn");
    rig.open(None, None);
    rig.clock.advance(1800.0);
    rig.launcher.round().unwrap();
    let released = rig.released();
    assert!(
        !released[0].reason.contains("Codex"),
        "{}",
        released[0].reason
    );
}
