//! A landing by verdict whose gate fails on a check that fails at its older base too keeps its
//! base and everything built there, and runs only that check on the replayed commit.

use ignite_core::protocol::client::Exit;

use super::{base_of, broken_b};

/// The check is fixed at the tip, so it passes on the replay. Nothing is filed against the old
/// base, and the rest of the gate is not run at another commit.
#[test]
fn a_check_fixed_since_the_base_runs_on_the_replay_and_the_gate_is_kept() {
    let world = broken_b();
    world.git.land_other(&[("b.txt", "broken")]);
    let base = world.git.tip_now();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), base);
    let runs = world.gate.checks_runs.lock().unwrap().clone();
    let ran: Vec<_> = runs.iter().map(|(_, ran)| ran.clone()).collect();
    assert_eq!(
        ran,
        vec![vec!["unit:both".to_owned()]; 2],
        "base, then replay"
    );
    assert!(world.hub.hub.regressions().is_empty());
    assert_eq!(world.git.pushes().len(), 1);
    // A later landing that reused the verdict would not know to run the check on its replay.
    assert!(
        reply.text.contains("not stored: 1 of its checks"),
        "{}",
        reply.text
    );
    assert!(world.hub.hub.stored_verdicts().is_empty());
}

/// The check still fails at the tip, so the replay files it as a regression there and the
/// landing goes on, as a landing on the tip does.
#[test]
fn a_check_that_still_fails_at_the_tip_is_filed_there_and_left_out() {
    let world = broken_b();
    world.git.land_other(&[("b.txt", "broken")]);
    let base = world.git.tip_now();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("c.txt", "later")]);
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), base);
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    assert_eq!(regressions[0].first_bad, tip);
    assert_eq!(world.git.pushes().len(), 1);
}

/// The base's fault hid that the change breaks the check as well. With the fault fixed at the
/// tip, the replay shows it, and nothing is pushed.
#[test]
fn a_change_that_breaks_the_check_too_is_refused_at_the_replay() {
    let world = broken_b();
    let mut broken_by = world.gate.broken_by.lock().unwrap();
    broken_by.push(("unit:both", "a.txt", "bad"));
    drop(broken_by);
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "bad")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("unit:both: passes on staging"),
        "{}",
        reply.text
    );
    assert!(world.git.pushes().is_empty());
    assert!(world.hub.hub.regressions().is_empty());
}

/// The gate runs a check whose own file the change edits even when it is left out, so it fails
/// again. Only a gate on the tip can judge the edit, and the landing rebases there.
#[test]
fn a_failing_check_that_the_change_edits_is_judged_by_a_gate_on_the_tip() {
    let world = broken_b();
    world.gate.edited.lock().unwrap().push("unit:both");
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "fixed")]);
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), tip);
    assert_eq!(world.git.pushes().len(), 1);
}
