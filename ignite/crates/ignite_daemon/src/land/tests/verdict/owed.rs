//! A landing by verdict gets its turn by the time of the checks that still lack a verdict at the
//! new tip, not by the time of its longest recheck (see `Turns::weigh` in `land::turn`).

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use ignite_core::protocol::client::Exit;

use super::super::watch::in_activity;
use super::builds::{staging_moves, two_set_world};
use super::turn::{LONG_S, gated};
use super::{World, in_verdict_mode, world};

const SET_A: &str = "cards/set_a/a.rs";
const SET_B: &str = "cards/set_b/b.rs";

/// Two checks that take these times and share no input that others edit, in a container whose one
/// tree keeps its builds.
fn timed(set_a: f64, set_b: f64) -> World {
    let world = two_set_world();
    world.trees.only_tree.store(true, Ordering::SeqCst);
    let times = [("unit:set_a", set_a), ("unit:set_b", set_b)];
    world.gate.took.lock().unwrap().extend(times);
    world
}

/// Another machine tries to land an edit of each of `paths` during the recheck of that number,
/// which takes `seconds` if it gets the lease. Returns whether each try got it.
fn tries(world: &World, paths: &'static [&'static str], seconds: f64) -> Arc<Mutex<Vec<bool>>> {
    let won = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let slot = won.clone();
    world.gate.during_recheck(move || {
        let mut won = slot.lock().unwrap();
        let n = won.len();
        let Some(path) = paths.get(n) else { return };
        won.push(hub.other_takes("staging", || {
            git.land_other(&[(path, &format!("moved {n}"))]);
        }));
        if won[n] {
            clock.advance(seconds);
        }
    });
    won
}

fn passes(world: &World) -> (u64, usize) {
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.hub.holder("staging"), None);
    let passes = reply.json.as_ref().unwrap()["passes"].as_u64().unwrap();
    (passes, world.hub.turns_taken())
}

/// The first recheck took 300 seconds, but the check that the newer commit sends back took 150.
/// The next pass is a turn, so no other landing can move the tip during it.
#[test]
fn a_long_recheck_whose_remaining_checks_are_short_is_followed_by_a_turn() {
    let world = timed(300.0, 150.0);
    let won = tries(&world, &[SET_B, SET_B], 300.0);
    assert_eq!(passes(&world), (2, 1));
    assert_eq!(*won.lock().unwrap(), [true, false]);
}

/// The check that is sent back each time takes a second more than a turn may last.
#[test]
fn a_landing_whose_remaining_check_needs_over_four_minutes_takes_no_turn() {
    let world = timed(LONG_S, 150.0);
    let won = tries(&world, &[SET_A, SET_A, SET_A], LONG_S);
    assert_eq!(passes(&world), (4, 0));
    assert_eq!(*won.lock().unwrap(), [true; 3]);
}

/// The second recheck ran only the short check. The commit that ends its pass sends the long one
/// back too, so the time of that last recheck is not what the next one needs.
#[test]
fn a_short_recheck_gives_no_turn_when_a_longer_check_is_sent_back() {
    let world = timed(LONG_S, 150.0);
    // The first pass keeps no tree here, so the second runs without the lease.
    world.trees.only_tree.store(false, Ordering::SeqCst);
    let won = tries(&world, &[SET_B, SET_A, SET_A], LONG_S);
    assert_eq!(passes(&world), (4, 0));
    assert_eq!(*won.lock().unwrap(), [true; 3]);
}

/// On December 27, 2026 a landing's first recheck was ended after 243 seconds, and none of the
/// checks of its second one began. Its third pass was refused a turn for those 243 seconds,
/// although what they had built was there, and the landing took eight passes.
#[test]
fn the_first_recheck_rules_no_turn_out_when_the_second_never_began() {
    let world = gated();
    staging_moves(&world, "b.txt", 243.0, &[true]);
    let git = world.git.clone();
    // The tip moves during the listing of the second recheck.
    let mut listings = world.gate.on_replay_listing.lock().unwrap();
    listings.push_back(Box::new(|| {}));
    listings.push_back(Box::new(move || {
        git.land_other(&[("b.txt", "during the listing")]);
    }));
    drop(listings);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    for said in ["so it was ended after 243 s", "none of its checks began"] {
        assert!(reply.text.contains(said), "{said}: {}", reply.text);
    }
    assert_eq!(reply.json.as_ref().unwrap()["passes"], 3);
    assert_eq!(world.hub.turns_taken(), 1);
}

/// Another landing holds the lease as the first pass is lost. A landing whose first pass took
/// over 10 minutes waits for its turn. A shorter one rechecks meanwhile without the lease.
#[test]
fn a_landing_with_a_long_first_pass_queues_for_its_turn_after_one_lost_pass() {
    for (gate_s, second) in [(601.0, "m-1:t.1"), (300.0, "thief")] {
        let mut world = in_verdict_mode(world());
        world.ctx.config.land.recheck_builds = true;
        world.gate.builds.lock().unwrap().push("unit");
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
        // The gate is most of the first pass.
        let (git, clock) = (world.git.clone(), world.clock.clone());
        world.queue_hook(move || {
            git.land_other(&[("b.txt", "during the gate")]);
            clock.advance(gate_s);
        });
        let (hub, git) = (world.hub.clone(), world.git.clone());
        let holders = Arc::new(Mutex::new(Vec::new()));
        let slot = holders.clone();
        world.gate.during_recheck(move || {
            let mut seen = slot.lock().unwrap();
            seen.push(hub.holder("staging"));
            if seen.len() == 1 {
                hub.steal_after_acquire.store(true, Ordering::SeqCst);
                git.land_other(&[("b.txt", "moved")]);
            } else {
                hub.leases.lock().unwrap().remove("staging");
            }
        });
        let hub = world.hub.clone();
        Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |_| {
            hub.leases.lock().unwrap().remove("staging");
        });

        passes(&world);

        let seen = holders.lock().unwrap();
        assert_eq!(seen[1].as_deref(), Some(second), "{gate_s}: {seen:?}");
    }
}
