//! A ticket that lost two landings to rebase conflicts has its next one protected: landings that
//! conflict with it wait before their push (see `land::protection`).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use ignite_core::ids::{Commit, TicketId};
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{
    PROTECTED_S, ProtectedLanding, ProtectionRequest, ProtectionStep,
};
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Hub};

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

/// Every pause advances the clock, and `during` runs in each with its count, from 0.
fn in_each_pause(world: &mut World, during: impl Fn(u32) + Send + Sync + 'static) {
    let (count, clock) = (AtomicU32::new(0), world.clock.clone());
    let landing = Arc::get_mut(&mut world.landing).unwrap();
    landing.pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        during(count.fetch_add(1, Ordering::SeqCst));
    });
}

/// The protected landing never ends, and the hub goes on naming it: another landing of its ticket
/// begins as soon as one does, on an older hub that gives each of them all the time again.
#[test]
fn a_landing_waits_30_minutes_in_all_for_protected_ones_and_then_lands() {
    let mut world = protecting();
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let (hub, commit) = (world.hub.clone(), head(&world, "tree-01"));
    let named = Arc::new(AtomicU32::new(0));
    let seen = named.clone();
    in_each_pause(&mut world, move |n| {
        for _ in 0..2 {
            ask(&hub, "t.1", ProtectionStep::Lost);
        }
        let landing = Timestamp::EPOCH.plus_seconds(f64::from(n));
        let commit = commit.clone();
        ask(&hub, "t.1", ProtectionStep::Protect { landing, commit });
        let look = ask(&hub, "t.2", ProtectionStep::Look);
        seen.fetch_add(u32::from(look.is_some()), Ordering::SeqCst);
    });
    let began = world.clock.now();

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let waited = world.clock.now().seconds_since(began);
    assert!((waited - PROTECTED_S).abs() < 1e-6, "{waited}");
    assert_eq!(named.load(Ordering::SeqCst), 180);
    assert_eq!(world.git.pushes().len(), 1);
}

/// The protected landing ends, and `staging` has moved meanwhile. The landing that waited does not
/// queue for the lease with a pass that is lost.
#[test]
fn a_landing_whose_tip_moved_while_it_waited_begins_its_next_pass_without_the_lease() {
    let mut world = protecting();
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let (hub, git) = (world.hub.clone(), world.git.clone());
    in_each_pause(&mut world, move |n| {
        if n == 2 {
            git.land_other(&[("other.txt", "other")]);
            let landing = Timestamp::EPOCH;
            ask(&hub, "t.1", ProtectionStep::End { landing });
        }
    });

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let lost = "during the wait for the protected t.1";
    assert!(reply.text.contains(lost), "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    // Only the pass that lands takes it.
    assert_eq!(world.hub.acquired.lock().unwrap().len(), 1);
}

/// `staging` moves in the third pause and the protected landing ends in the tenth. The pass that
/// the move ended polls no more: the next one begins there, rechecks, and does the rest of the
/// waiting.
#[test]
fn a_landing_whose_tip_moves_begins_its_next_pass_while_the_protected_one_goes_on() {
    for by_verdict in [false, true] {
        let mut world = protecting();
        if by_verdict {
            world = in_verdict_mode(world);
        }
        protect_t1(&world);
        world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
        let (hub, git) = (world.hub.clone(), world.git.clone());
        let paused = Arc::new(AtomicU32::new(0));
        let count = paused.clone();
        in_each_pause(&mut world, move |n| {
            assert_eq!(hub.holder("staging"), None);
            count.store(n + 1, Ordering::SeqCst);
            if n == 2 {
                // A file that the gate's checks read, so that the next pass runs them again.
                git.land_other(&[("b.txt", "other")]);
            }
            if n == 9 {
                let landing = Timestamp::EPOCH;
                ask(&hub, "t.1", ProtectionStep::End { landing });
            }
        });
        let began = world.clock.now();

        let reply = world.land_as("tree-02", "local_b");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        // It polled the lost pass 3 times and not 10, and waited no longer in all.
        let lost = "30 s in the 1 pass before it, 70 s in pass 2 (";
        assert!(reply.text.contains(lost), "{}", reply.text);
        assert_eq!(paused.load(Ordering::SeqCst), 10);
        let waited = world.clock.now().seconds_since(began);
        assert!((waited - 100.0).abs() < 1e-6, "{waited}");
        assert_eq!(world.hub.acquired.lock().unwrap().len(), 1);
        assert_eq!(world.git.pushes().len(), 1);
    }
}

/// `staging` moves in every third pause and the protected landing never ends. All the passes share
/// the 30 minutes, none takes the lease before they are over, and the landing does not give up.
#[test]
fn a_landing_shares_its_wait_for_protected_ones_between_its_passes() {
    let mut world = protecting();
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let (hub, git, commit) = (
        world.hub.clone(),
        world.git.clone(),
        head(&world, "tree-01"),
    );
    in_each_pause(&mut world, move |n| {
        assert_eq!(hub.acquired.lock().unwrap().len(), 0);
        for _ in 0..2 {
            ask(&hub, "t.1", ProtectionStep::Lost);
        }
        let landing = Timestamp::EPOCH.plus_seconds(f64::from(n));
        let commit = commit.clone();
        ask(&hub, "t.1", ProtectionStep::Protect { landing, commit });
        if n % 3 == 2 && n < 177 {
            git.land_other(&[("other.md", &format!("other {n}"))]);
        }
    });
    let began = world.clock.now();

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 60 ("), "{}", reply.text);
    let waited = world.clock.now().seconds_since(began);
    assert!((waited - PROTECTED_S).abs() < 1e-6, "{waited}");
    assert_eq!(world.hub.acquired.lock().unwrap().len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
}

/// `staging` moved during the gate, so the pass is lost before it would wait.
#[test]
fn a_landing_whose_pass_is_already_lost_rechecks_before_it_waits() {
    let mut world = protecting();
    protect_t1(&world);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let git = world.git.clone();
    world.queue_hook(move || git.land_other(&[("b.txt", "other")]));
    let pauses = end_t1_in_the_third_pause(&mut world);
    let (seen, count) = (Arc::new(AtomicU32::new(u32::MAX)), pauses.clone());
    let at_second_gate = seen.clone();
    world.queue_hook(move || {
        at_second_gate.store(count.load(Ordering::SeqCst), Ordering::SeqCst);
    });

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let lost = "before the wait for the protected t.1";
    assert!(reply.text.contains(lost), "{}", reply.text);
    assert_eq!(seen.load(Ordering::SeqCst), 0);
    assert_eq!(pauses.load(Ordering::SeqCst), 3);
}

/// Another landing holds the lease for its turn and lands. This one's checks take too long for a
/// turn, so it leaves the queue as soon as that moves the tip, and lands when it has gated again.
#[test]
fn a_landing_with_long_checks_leaves_the_queue_once_the_tip_moves() {
    let mut world = protecting();
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "a by t.2")]);
    let (clock, hub) = (world.clock.clone(), world.hub.clone());
    world.queue_hook(move || {
        clock.advance(600.0);
        let until = clock.now().plus_seconds(10_000.0);
        let turn = ("m-2:t.3".to_owned(), until);
        hub.leases
            .lock()
            .unwrap()
            .insert("staging".to_owned(), turn);
    });
    let hub = world.hub.clone();
    world.queue_hook(move || {
        // The holder still has the lease when the second gate begins.
        assert_eq!(hub.holder("staging").as_deref(), Some("m-2:t.3"));
        assert_eq!(hub.left.lock().unwrap().len(), 1);
        hub.leases.lock().unwrap().clear();
    });
    let git = world.git.clone();
    in_each_pause(&mut world, move |n| {
        if n == 0 {
            git.land_other(&[("a.md", "other")]);
        }
    });

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
}
