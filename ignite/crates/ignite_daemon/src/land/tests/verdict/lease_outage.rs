//! The `staging` lease of a cloud session's landing while the hub gives no usable answer. In
//! these worlds each pass runs one gate or one recheck, so their number says how many passes the
//! landing needed.

use ignite_core::protocol::tickets::LeaseOp;
use ignite_core::time::Timestamp;

use super::*;

/// A ticket with a passed gate, and a commit on staging since that its replay must recheck.
fn gated() -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    store_verdict(&world, &base_of(&world));
    world.git.land_other(&[("b.txt", "other 0")]);
    world
}

/// A ticket whose landing is gated on the exact tip.
fn on_the_exact_tip() -> World {
    let world = world();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world
}

/// Has another landing hold the lease until `seconds` after the test's start.
fn other_holds_until(world: &World, seconds: f64) {
    world.hub.leases.lock().unwrap().insert(
        "staging".to_owned(),
        (
            "m-2:other".to_owned(),
            Timestamp::EPOCH.plus_seconds(seconds),
        ),
    );
}

fn unanswered(world: &World, op: impl FnMut(&LeaseOp) -> bool + Send + 'static) {
    *world.hub.unanswered.lock().unwrap() = Some(Box::new(op));
}

/// Lands the ticket, and holds that it did so in its first pass. Returns the seconds it took.
fn lands_in_one_pass(world: &World) -> f64 {
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!reply.text.contains("in pass 2"), "{}", reply.text);
    // A pass runs its gate on the exact tip, or rechecks its replay.
    let gates = world.gate.passes.lock().unwrap().len();
    let rechecks = world.gate.checks_runs.lock().unwrap().len();
    assert_eq!(gates + rechecks, 1);
    assert_eq!(world.git.pushes().len(), 1);
    world.clock.now().seconds_since(Timestamp::EPOCH)
}

/// At 4:30:52 PM Pacific on 2026-12-23 nine landings that waited for the lease got an answer that
/// was neither a grant nor a refusal. They took it for a grant, and lost their passes when the
/// hub then said that another landing had the lease.
#[test]
fn a_landing_that_waits_keeps_its_pass_when_the_hub_answers_with_errors() {
    let world = gated();
    other_holds_until(&world, 200.0);
    let mut asked = 0;
    unanswered(&world, move |_| {
        asked += 1;
        // The hub says who has the lease, then fails four times, then answers again.
        (2..=5).contains(&asked)
    });

    let took = lands_in_one_pass(&world);

    assert!((200.0..=215.0).contains(&took), "{took} s");
    assert_eq!(world.hub.holder("staging"), None);
}

/// The hub is silent until the landing goes on without the lease, and then says that another
/// landing has it.
#[test]
fn a_lease_the_hub_never_granted_is_waited_for_again_without_losing_the_pass() {
    for world in [gated(), on_the_exact_tip()] {
        other_holds_until(&world, 400.0);
        let mut silent = true;
        unanswered(&world, move |op| {
            silent &= !matches!(op, LeaseOp::Renew { .. });
            silent
        });

        let took = lands_in_one_pass(&world);

        assert!((400.0..=415.0).contains(&took), "{took} s");
        assert_eq!(world.hub.holder("staging"), None);
    }
}

#[test]
fn a_landing_ends_when_the_hub_never_answers_for_the_lease() {
    for world in [gated(), on_the_exact_tip()] {
        unanswered(&world, |_| true);

        let took = lands_in_one_pass(&world);

        assert!((180.0..=200.0).contains(&took), "{took} s");
    }
}

/// The landing loses its first pass to a thief of its lease. Its early turn is only for a free
/// lease, so without an answer the second pass goes on with no turn.
#[test]
fn an_early_turn_is_not_taken_when_the_hub_gives_no_answer() {
    let world = gated();
    world.hub.steal_after_acquire.store(true, Ordering::SeqCst);
    unanswered(&world, |op| {
        matches!(op, LeaseOp::Acquire { no_queue: true, .. })
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 0);
}
