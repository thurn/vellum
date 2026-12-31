//! A landing that is near the front of the queue for the `staging` lease runs the recheck of its
//! turn while it waits (see `land::turn::ahead`).

use std::sync::{Arc, Mutex};
use std::thread;

use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::traits::Clock;
use ignite_store::hub::leases::WAITER_SECONDS;

use super::super::fakes::LeaseHub;
use super::super::watch::in_activity;
use super::super::world_with_checks;
use super::turn::{SHORT_S, gated, other_lands};
use super::{World, in_verdict_mode};
use crate::steps;

const OWN: &str = "m-1:t.1";
const BUSY: &str = "m-2:busy";
const FREE: &str = "";

/// Another landing has the lease until the test frees it. This one is `position`th in the queue.
fn lease_busy(hub: &LeaseHub, position: u32) {
    let until = hub.clock.now().plus_seconds(1.0e6);
    let busy = (BUSY.to_owned(), until);
    (hub.leases.lock().unwrap()).insert("staging".to_owned(), busy);
    *hub.position.lock().unwrap() = Some(position);
}

fn lease_free(hub: &LeaseHub) {
    hub.leases.lock().unwrap().remove("staging");
}

fn wait_until(done: impl Fn() -> bool) {
    while !done() {
        thread::yield_now();
    }
}

/// Waits until this landing got the lease that the other one gave back.
fn granted(hub: &LeaseHub) {
    lease_free(hub);
    wait_until(|| hub.holder("staging").as_deref() == Some(OWN));
}

fn stopped() -> bool {
    steps::current()
        .expect("the landing's activity")
        .stop_requested()
}

/// What a test saw: who had the lease as each recheck began.
type Holders = Arc<Mutex<Vec<Option<String>>>>;

/// Lands `t.1` after another landing has moved the tip during its first recheck and a third one
/// has taken the lease, for which `t.1` waits as the `position`th. Calls `during` with the number
/// of each later recheck, 2 for the first. The lease is freed in the `frees`th pause.
fn lands(
    world: &mut World,
    position: u32,
    frees: usize,
    during: impl Fn(usize) + Send + 'static,
) -> (Reply, Holders) {
    let holders = Holders::default();
    let (hub, git, slot) = (world.hub.clone(), world.git.clone(), holders.clone());
    world.gate.during_recheck(move || {
        let n = {
            let mut holders = slot.lock().unwrap();
            holders.push(hub.holder("staging"));
            holders.len()
        };
        if n == 1 {
            assert!(other_lands(&hub, &git, 1));
            lease_busy(&hub, position);
        } else {
            during(n);
        }
    });
    let (hub, clock, pauses) = (world.hub.clone(), world.clock.clone(), Mutex::new(0));
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        let mut pauses = pauses.lock().unwrap();
        *pauses += 1;
        if *pauses == frees {
            lease_free(&hub);
        }
    });
    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));
    (reply, holders)
}

/// The checks that each recheck ran, by how many there were.
fn ran(world: &World) -> Vec<usize> {
    let runs = world.gate.checks_runs.lock().unwrap();
    runs.iter().map(|(_, ran)| ran.len()).collect()
}

/// The holders that `seen` has, as an empty text where nobody had the lease.
fn holds(seen: &Holders) -> Vec<String> {
    let seen = seen.lock().unwrap();
    seen.iter()
        .map(|holder| holder.clone().unwrap_or_default())
        .collect()
}

/// The commit pushed is on the newest tip.
fn landed_on(world: &World, tip: &ignite_core::ids::Commit) {
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    assert_eq!(world.git.parent_of(&pushes[0].1).as_ref(), Some(tip));
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn a_landing_near_the_front_builds_before_its_turn_which_then_builds_nothing() {
    for position in [1, 2] {
        let mut world = gated();
        let (reply, holders) = lands(&mut world, position, 3, |_| {});

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        // One run ahead for the one tip, however long the wait. The turn has no check left.
        assert_eq!(holds(&holders), [FREE, BUSY, OWN]);
        assert_eq!(ran(&world), [1, 1, 0]);
        assert_eq!(world.hub.turns_taken(), 1);
        assert_eq!(reply.json.as_ref().unwrap()["passes"], 2);
        // The hub hears that the turn has nothing left to check, so it counts as a short one.
        let turn = world.hub.acquired.lock().unwrap().last().cloned().unwrap();
        assert_eq!(turn["recheck_s"], 0.0);
        // It never gave up its place, not even between the two passes.
        assert!(world.hub.left.lock().unwrap().is_empty());
        assert_eq!(world.hub.holder("staging"), None);
        assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
    }
}

#[test]
fn a_landing_third_in_the_queue_builds_only_in_its_turn() {
    let mut world = gated();
    let (reply, holders) = lands(&mut world, 3, 3, |_| {});

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(holds(&holders), [FREE, OWN]);
    assert_eq!(world.hub.turns_taken(), 1);
}

/// The hub forgets a waiter that has not asked for a minute. The run lasts over two, and the
/// landing asks again after each part of it.
#[test]
fn a_landing_keeps_its_place_during_a_run_that_outlasts_the_hubs_memory_of_a_waiter() {
    let mut world = gated();
    let (hub, clock) = (world.hub.clone(), world.clock.clone());
    let part_s = WAITER_SECONDS * 0.75;
    let (reply, _) = lands(&mut world, 1, 1, move |n| {
        for _ in 0..3 * usize::from(n == 2) {
            clock.advance(part_s);
            let now = clock.now();
            wait_until(|| hub.waited.lock().unwrap().contains(&now));
        }
    });

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(ran(&world), [1, 1, 0]);
    let waited = world.hub.waited.lock().unwrap().clone();
    let gaps = waited.windows(2).map(|two| two[1].seconds_since(two[0]));
    assert!(gaps.into_iter().all(|gap| gap < WAITER_SECONDS));
    assert!(world.hub.left.lock().unwrap().is_empty());
}

#[test]
fn a_run_on_the_present_tip_goes_on_in_the_turn_that_begins_during_it() {
    let mut world = gated();
    let hub = world.hub.clone();
    let (reply, holders) = lands(&mut world, 1, 0, move |n| {
        if n == 2 {
            granted(&hub);
            // Nobody else can move the tip from here on.
            assert!(!hub.other_takes("staging", || ()));
        }
    });

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(holds(&holders), [FREE, BUSY, OWN]);
    assert_eq!(ran(&world), [1, 1, 0]);
    assert_eq!(world.hub.turns_taken(), 1);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
}

/// The turn began when the lease was granted, so its limit counts from there.
#[test]
fn a_turn_that_begins_during_a_run_ends_at_its_limit_and_the_landing_goes_on() {
    let mut world = gated();
    let (hub, clock) = (world.hub.clone(), world.clock.clone());
    let (reply, holders) = lands(&mut world, 1, 0, move |n| {
        if n == 2 {
            clock.advance(SHORT_S);
            granted(&hub);
            let began = clock.now();
            wait_until(|| {
                clock.advance(1.0);
                stopped()
            });
            assert!(clock.now().seconds_since(began) >= SHORT_S);
        }
    });

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // The pass runs what was cut off, without the lease and in the same tree.
    assert_eq!(holds(&holders), [FREE, BUSY, FREE]);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.trees.leased.lock().unwrap().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn a_run_on_an_older_tip_is_stopped_by_the_turn_which_checks_the_new_tip() {
    let mut world = gated();
    let (hub, git) = (world.hub.clone(), world.git.clone());
    let (reply, holders) = lands(&mut world, 1, 0, move |n| {
        if n == 2 {
            git.land_other(&[("b.txt", "other 2")]);
            lease_free(&hub);
            wait_until(stopped);
        }
    });

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // The turn runs the check that the new commit touches, in the tree of the stopped run.
    assert_eq!(holds(&holders), [FREE, BUSY, OWN]);
    assert_eq!(ran(&world), [1, 0, 1]);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.trees.leased.lock().unwrap().len(), 1);
    let moved = world.git.parent_of(&world.git.pushes()[0].1).unwrap();
    assert_eq!(moved, world.git.parent_of(&world.git.tip_now()).unwrap());
    landed_on(&world, &moved);
}

/// The tip moves while the landing still waits, so it runs its checks once more, on that one.
#[test]
fn a_landing_builds_again_for_a_tip_that_moved_during_its_wait() {
    let mut world = gated();
    let git = world.git.clone();
    let (reply, holders) = lands(&mut world, 2, 2, move |n| {
        if n == 2 {
            git.land_other(&[("b.txt", "other 2")]);
        }
    });

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(holds(&holders), [FREE, BUSY, BUSY, OWN]);
    assert_eq!(ran(&world), [1, 1, 1, 0]);
    // Runs ahead of a turn are no passes, so they bring the landing no nearer to giving up.
    assert_eq!(reply.json.as_ref().unwrap()["passes"], 2);
}

/// Only the pass after it says whose failure it is, and that needs no lease.
#[test]
fn a_check_that_fails_before_the_turn_takes_the_landing_out_of_the_queue() {
    for during_run in [false, true] {
        let mut world = gated();
        let breaks = vec![("a.txt", "mine"), ("b.txt", "other 1")];
        let rule = ("unit:both", breaks);
        world.gate.unbuildable_with.lock().unwrap().push(rule);
        let hub = world.hub.clone();
        let (reply, holders) = lands(&mut world, 1, 0, move |n| {
            if n == 2 && during_run {
                granted(&hub);
            }
        });

        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        assert!(reply.text.contains("passes on staging"), "{}", reply.text);
        assert!(world.git.pushes().is_empty());
        assert_eq!(world.hub.turns_taken(), usize::from(during_run));
        // Neither the check's second run nor its comparison held the lease.
        assert!(!holds(&holders).iter().any(|holder| holder == OWN));
        assert_ne!(world.hub.holder("staging").as_deref(), Some(OWN));
        let left = usize::from(!during_run);
        assert_eq!(world.hub.left.lock().unwrap().len(), left);
    }
}

/// The landing's tree goes to one that waits for a tree, so it has nothing to build in.
#[test]
fn a_landing_that_gave_its_tree_away_builds_nothing_while_it_waits() {
    let mut world = gated();
    let waiter = "m-1:t.9:replay".to_owned();
    (world.trees.landing_waiters.lock().unwrap()).push(waiter);
    let (reply, holders) = lands(&mut world, 2, 2, |_| {});

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!holds(&holders).iter().any(|holder| holder == BUSY));
}

/// Two passes are lost while the overlap check is listed, so the landing waits for its turn. The
/// check that its gate left to the replay passes while it waits, and `staging` changes its input
/// during that run. Its pass counts on any tip, so neither the next run nor the turn repeats it.
#[test]
fn a_check_left_to_the_replay_that_passes_before_the_turn_does_not_run_again() {
    let mut world = in_verdict_mode(world_with_checks(vec![
        ("unit:both", vec!["a.txt", "b.txt"]),
        ("lint:size", vec!["d.txt", "c.txt"]),
    ]));
    world.ctx.config.land.recheck_on_overlap = vec!["lint:size".parse().unwrap()];
    let incomplete = ("unit:both", "b.txt", "no-calibration");
    world.gate.incomplete_by.lock().unwrap().push(incomplete);
    world
        .git
        .land_other(&[("b.txt", "no-calibration"), ("d.txt", "old")]);
    world.hold("tree-01", "t.1", "local_a", &[("d.txt", "mine")]);
    world
        .git
        .land_other(&[("b.txt", "fixed"), ("d.txt", "theirs")]);
    let merged =
        std::iter::repeat_with(|| super::super::repo::edits(&[("d.txt", "both")])).take(20);
    world.git.repo.lock().unwrap().replay_merges.extend(merged);
    let mut hooks = world.gate.on_replay_listing.lock().unwrap();
    for n in ["1", "2"] {
        let (git, hub) = (world.git.clone(), world.hub.clone());
        hooks.push_back(Box::new(move || {
            assert!(hub.other_takes("staging", || {
                git.land_other(&[("c.txt", n)]);
            }));
            if n == "2" {
                lease_busy(&hub, 1);
            }
        }));
    }
    drop(hooks);
    let (hub, git) = (world.hub.clone(), world.git.clone());
    let holders = Holders::default();
    let slot = holders.clone();
    world.gate.during_recheck(move || {
        let mut holders = slot.lock().unwrap();
        holders.push(hub.holder("staging"));
        if holders.len() == 1 {
            git.land_other(&[("b.txt", "fixed again")]);
        }
    });
    let (hub, clock, pauses) = (world.hub.clone(), world.clock.clone(), Mutex::new(0));
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        let mut pauses = pauses.lock().unwrap();
        *pauses += 1;
        if *pauses == 3 {
            lease_free(&hub);
        }
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let replays = world.gate.replayed_checks.lock().unwrap().clone();
    let left: Vec<_> = replays
        .iter()
        .filter(|checks| checks.iter().any(|check| check.as_str() == "unit:both"))
        .collect();
    assert_eq!(left.len(), 1, "{replays:?}: {}", reply.text);
    assert_eq!(holds(&holders)[0], BUSY, "{replays:?}: {}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}
