//! A ticket that lost two landings to rebase conflicts has its next one protected: landings that
//! conflict with it wait before their push (see `land::protection`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{ProtectedLanding, ProtectionRequest, ProtectionStep};
use ignite_core::time::Timestamp;
use ignite_core::traits::Hub;

use super::fakes::LeaseHub;
use super::verdict::in_verdict_mode;
use super::watch::in_activity;
use super::{World, world};
use crate::steps;

/// A world whose hub protects landings and whose replays conflict as Git's do.
fn protecting() -> World {
    let world = world();
    *world.hub.protection_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    world
}

fn ask(hub: &LeaseHub, ticket: &str, step: ProtectionStep) -> Option<ProtectedLanding> {
    let ticket = TicketId::new(ticket).unwrap();
    let request = ProtectionRequest { ticket, step };
    hub.landing_protection(&request).unwrap().protected
}

fn tree(name: &str) -> PathBuf {
    PathBuf::from(format!("/ignite-test-trees/{name}"))
}

fn head(world: &World, name: &str) -> Commit {
    world.git.repo.lock().unwrap().checked_out[&tree(name)].clone()
}

/// Another machine runs the protected landing of `t.1`, whose commit changes `a.txt`.
fn protect_t1(world: &World) {
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "a by t.1")]);
    for _ in 0..2 {
        ask(&world.hub, "t.1", ProtectionStep::Lost);
    }
    let protect = ProtectionStep::Protect {
        landing: Timestamp::EPOCH,
        commit: head(world, "tree-01"),
    };
    ask(&world.hub, "t.1", protect);
}

/// Ends the landing of `t.1` in the third pause of any landing. Returns the count of pauses, and
/// fails if a landing pauses with the `staging` lease.
fn end_t1_in_the_third_pause(world: &mut World) -> Arc<AtomicU32> {
    let pauses = Arc::new(AtomicU32::new(0));
    let (count, hub, clock) = (pauses.clone(), world.hub.clone(), world.clock.clone());
    let landing = Arc::get_mut(&mut world.landing).unwrap();
    landing.pause = Arc::new(move |seconds| {
        assert_eq!(hub.holder("staging"), None);
        clock.advance(seconds);
        if count.fetch_add(1, Ordering::SeqCst) == 2 {
            let landing = Timestamp::EPOCH;
            ask(&hub, "t.1", ProtectionStep::End { landing });
        }
    });
    pauses
}

#[test]
fn two_landings_ended_by_conflicts_protect_the_next_one_until_it_ends() {
    let world = protecting();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let look = |world: &World| {
        let (hub, seen) = (world.hub.clone(), seen.clone());
        move || {
            let found = ask(&hub, "t.2", ProtectionStep::Look);
            seen.lock().unwrap().push(found);
        }
    };
    // Each of the first two landings is in its first gate when a conflicting commit lands.
    for n in 0..2 {
        let (git, note) = (world.git.clone(), look(&world));
        world.queue_hook(move || {
            note();
            git.land_other(&[("a.txt", &format!("theirs {n}"))]);
            let activity = steps::current().expect("the landing's activity");
            activity.wait_stop_requested(std::time::Duration::from_secs(120));
        });
        let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));
        assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
        // The worker resolves the conflict on the new tip.
        world.git.start(&tree("tree-01"), &[("a.txt", "mine")]);
    }
    world.queue_hook(look(&world));
    let commit = head(&world, "tree-01");

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let ticket = TicketId::new("t.1").unwrap();
    let protected = Some(ProtectedLanding { ticket, commit });
    assert_eq!(*seen.lock().unwrap(), [None, None, protected]);
    assert_eq!(ask(&world.hub, "t.2", ProtectionStep::Look), None);
    let published = world.trees.protected.lock().unwrap().clone();
    assert_eq!(published, [Some(head(&world, "tree-01")), None]);
}

#[test]
fn a_landing_that_conflicts_with_the_protected_one_waits_and_lands_with_its_gate() {
    let mut world = protecting();
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let pauses = end_t1_in_the_third_pause(&mut world);

    let (activity, reply) = in_activity(|| world.land_as("tree-02", "local_b"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(pauses.load(Ordering::SeqCst), 3);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
    drop(activity);
}

/// The landing that asked first does not conflict with this one, and the second one does.
#[test]
fn a_landing_waits_for_any_of_the_protected_ones_it_conflicts_with() {
    let mut world = protecting();
    world.hold("tree-03", "t.3", "local_c", &[("c.txt", "c by t.3")]);
    for _ in 0..2 {
        ask(&world.hub, "t.3", ProtectionStep::Lost);
    }
    let protect = ProtectionStep::Protect {
        landing: Timestamp::EPOCH,
        commit: head(&world, "tree-03"),
    };
    ask(&world.hub, "t.3", protect);
    world.clock.advance(1.0);
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let pauses = end_t1_in_the_third_pause(&mut world);

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(pauses.load(Ordering::SeqCst), 3);
}

#[test]
fn a_landing_by_verdict_waits_for_the_protected_one_too() {
    let mut world = in_verdict_mode(protecting());
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let pauses = end_t1_in_the_third_pause(&mut world);

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(pauses.load(Ordering::SeqCst), 3);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 1);
}

#[test]
fn a_landing_that_does_not_conflict_with_the_protected_one_pushes_at_once() {
    let mut world = protecting();
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("b.txt", "b by t.2")]);
    let pauses = end_t1_in_the_third_pause(&mut world);

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(pauses.load(Ordering::SeqCst), 0);
}

/// The other landing took its place while this one waited for the lease.
#[test]
fn a_landing_protected_while_another_has_the_lease_is_seen_before_the_push() {
    let mut world = protecting();
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "a by t.1")]);
    let commit = head(&world, "tree-01");
    let pauses = end_t1_in_the_third_pause(&mut world);
    let protected = Mutex::new(Some(commit));
    let db = world.hub.clone();
    world.hub.on_acquire(move |_| {
        let Some(commit) = protected.lock().unwrap().take() else {
            return;
        };
        ask(&db, "t.1", ProtectionStep::Lost);
        ask(&db, "t.1", ProtectionStep::Lost);
        let landing = Timestamp::EPOCH;
        ask(&db, "t.1", ProtectionStep::Protect { landing, commit });
    });

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(pauses.load(Ordering::SeqCst), 3);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 1);
}
