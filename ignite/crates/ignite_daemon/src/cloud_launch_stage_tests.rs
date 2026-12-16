//! The stages of a cloud launch, over the launcher rig of `cloud_launch_tests.rs`: a give-back
//! before the worker's first contact names the last stage the launch reached and how long after
//! the reservation, the timings survive a restart, a slot given back is filled again, and a
//! worker that claims late keeps its session.

use serde_json::json;

use ignite_core::time::Timestamp;

use super::tests::{LAUNCH_OUTPUT, Rig, START};
use super::*;

fn times(contact_s: Option<f64>) -> LaunchTimes {
    LaunchTimes {
        reserved_at: Timestamp::from_millis(START),
        routine_s: Some(0.0),
        prompt_s: Some(0.0),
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
