//! A landing that keeps losing the tip during its recheck takes the `staging` lease for a turn
//! and rechecks under it (see `land::turn`). In these worlds `unit` is a build
//! family, the ticket changes `a.txt` and other landings change `b.txt`, so each replay rechecks
//! `unit:both`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ignite_core::ids::{Oid, TreeId};
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::ProtectionStep;
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;

use super::super::fakes::{LeaseHub, TestGit, hex};
use super::super::protection::{ask, blocked, head, in_each_pause};
use super::super::watch::in_activity;
use super::{World, base_of, in_verdict_mode, store_verdict, world};
use crate::land::env::GateTree;
use crate::steps;

/// A ticket with a passed gate, and a commit on staging since that its replay must recheck.
pub(super) fn gated() -> World {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    store_verdict(&world, &base_of(&world));
    world.git.land_other(&[("b.txt", "other 0")]);
    world
}

/// Another machine tries once to land an edit of `b.txt`. Returns whether it got the lease.
pub(in crate::land::tests) fn other_lands(hub: &LeaseHub, git: &TestGit, n: u32) -> bool {
    hub.other_takes("staging", || {
        git.land_other(&[("b.txt", &format!("other {n}"))]);
    })
}

/// A recheck too long for a turn.
pub(super) const LONG_S: f64 = 241.0;

/// The longest recheck that fits in a turn.
pub(in crate::land::tests) const SHORT_S: f64 = 240.0;

/// Has another machine try to land during every recheck, which is so slower than each of its
/// landings. Each recheck that loses takes `seconds`. The lease of a turn is renewed by a thread
/// that sleeps in real time, so the clock stands still during one. Returns whether each try got
/// the lease, in order.
fn others_land_during_rechecks(world: &World, seconds: f64) -> Arc<Mutex<Vec<bool>>> {
    others_land_during_first_rechecks(world, u32::MAX, seconds)
}

/// As [`others_land_during_rechecks`], but only during the first `rechecks`.
pub(super) fn others_land_during_first_rechecks(
    world: &World,
    rechecks: u32,
    seconds: f64,
) -> Arc<Mutex<Vec<bool>>> {
    let tries = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, slot) = (world.hub.clone(), world.git.clone(), tries.clone());
    let clock = world.clock.clone();
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let n = count.fetch_add(1, Ordering::SeqCst) + 1;
        if n > rechecks {
            return;
        }
        let won = other_lands(&hub, &git, n);
        slot.lock().unwrap().push(won);
        if won {
            clock.advance(seconds);
        }
    });
    tries
}

/// The checks each recheck ran.
fn rechecks(world: &World) -> Vec<Vec<String>> {
    let runs = world.gate.checks_runs.lock().unwrap();
    runs.iter().map(|(_, ran)| ran.clone()).collect()
}

#[test]
fn a_short_recheck_holds_the_lease_after_one_lost_pass() {
    let world = gated();
    world.add_landing_tree("landing-2");
    let tries = others_land_during_rechecks(&world, 240.0);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*tries.lock().unwrap(), [true, false]);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    // The turn ran the checks of the pass before it, in the tree that pass kept.
    assert_eq!(rechecks(&world), vec![vec!["unit:both".to_owned()]; 2]);
    assert_eq!(world.trees.leased.lock().unwrap().len(), 1);
    let last = world.hub.acquired.lock().unwrap().last().cloned().unwrap();
    assert_eq!((&last["turn"], &last["lost"]), (&true.into(), &1.into()));
    // The hub orders its queue by how long the recheck is expected to take.
    assert!(last["recheck_s"].is_number(), "{last}");
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 2);
}

/// A landing that takes the lease for its push and finds the tip moved goes on to its turn with
/// that lease, so no landing that waits for it can move the tip again in between.
#[test]
fn a_short_recheck_that_lost_the_tip_keeps_the_lease_of_its_push_for_its_turn() {
    let world = gated();
    others_land_during_rechecks(&world, 240.0);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let said = world.hub.acquired.lock().unwrap().clone();
    let own: Vec<_> = said.iter().filter(|s| s["ticket"] == "t.1").collect();
    assert_eq!(own.len(), 2, "{own:?}");
    assert_eq!(
        (&own[0]["turn"], &own[0]["lost"]),
        (&false.into(), &0.into())
    );
    assert_eq!(
        (&own[1]["turn"], &own[1]["lost"]),
        (&true.into(), &1.into())
    );
    // It gave the lease back once, after the push.
    let released = world.hub.released.lock().unwrap().clone();
    assert_eq!(released, ["m-2:other", "m-1:t.1"]);
    assert_eq!(world.hub.holder("staging"), None);
}

/// A recheck of over 4 minutes would hold the lease too long. So its landing gives the lease back
/// after each lost pass and takes no turn, but it does not give up after three such passes. It
/// lands in the pass that the tip stands still for.
#[test]
fn a_long_recheck_never_holds_the_lease_and_lands_once_the_tip_stands_still() {
    let world = gated();
    let tries = others_land_during_first_rechecks(&world, 6, LONG_S);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*tries.lock().unwrap(), [true; 6]);
    assert!(reply.text.contains("in pass 7 ("), "{}", reply.text);
    // Every pass ran the same checks.
    assert_eq!(rechecks(&world), vec![vec!["unit:both".to_owned()]; 7]);
    assert_eq!(world.hub.turns_taken(), 0);
    let released = world.hub.released.lock().unwrap().clone();
    let mut expected = ["m-2:other", "m-1:t.1"].repeat(6);
    expected.push("m-1:t.1");
    assert_eq!(released, expected);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}

/// On 2026-12-23 a landing whose own change failed a check lost the tip in two of its turns. Each
/// turn had given the lease back when the check failed, two others landed while the check was
/// compared with `staging`, and the landing threw the comparison away and began again. No other
/// landing gets the lease before the check has failed, and its result on `staging` then refuses
/// the landing although the tip has moved.
#[test]
fn a_turn_keeps_the_tip_still_until_a_check_fails_and_its_comparison_still_counts() {
    let world = gated();
    let breaks = vec![("a.txt", "mine"), ("b.txt", "other 1")];
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("unit:both", breaks));
    let tries = others_land_during_rechecks(&world, 60.0);

    let reply = world.land_as("tree-01", "local_a");

    // The first pass, the turn, and the comparison after it.
    assert_eq!(*tries.lock().unwrap(), [true, false, true]);
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("passes on staging"), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
    assert_eq!(world.hub.holder("staging"), None);
}

/// The check fails on `staging` as well, which moves while it runs there. The reply does not blame
/// the turn, whose lease was free by then.
#[test]
fn a_pass_lost_after_a_failed_check_says_that_its_turn_had_ended() {
    let world = gated();
    let breaks = ("unit:both", "b.txt", "other 1");
    world.gate.broken_by.lock().unwrap().push(breaks);
    let tries = others_land_during_first_rechecks(&world, 3, 60.0);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*tries.lock().unwrap(), [true, false, true]);
    let why = "after a failed check had ended the turn";
    assert_eq!(reply.text.matches(why).count(), 1, "{}", reply.text);
}

/// Another landing takes the lease as the first pass is lost, so the second pass rechecks without
/// the lease instead of waiting. Having lost that one too, the landing waits for its turn.
#[test]
fn a_short_recheck_does_not_wait_for_a_turn_after_one_lost_pass() {
    let world = gated();
    let (hub, git) = (world.hub.clone(), world.git.clone());
    let leased_to = Arc::new(Mutex::new(Vec::new()));
    let slot = leased_to.clone();
    world.gate.during_recheck(move || {
        let mut seen = slot.lock().unwrap();
        seen.push(hub.holder("staging"));
        match seen.len() {
            1 => hub.steal_after_acquire.store(true, Ordering::SeqCst),
            2 => {
                hub.leases.lock().unwrap().remove("staging");
                other_lands(&hub, &git, 2);
            }
            _ => {}
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let own = Some("m-1:t.1".to_owned());
    assert_eq!(
        *leased_to.lock().unwrap(),
        [None, Some("thief".to_owned()), own]
    );
    assert_eq!(world.hub.turns_taken(), 1);
    assert!(reply.text.contains("in pass 3 ("), "{}", reply.text);
}

/// The commit that moves the tip during the first recheck touches nothing the recheck read, so
/// the second pass answers it from the first one's result and pushes.
#[test]
fn a_recheck_is_not_repeated_when_the_new_commits_touch_none_of_its_inputs() {
    let world = gated();
    let (hub, git, count) = (world.hub.clone(), world.git.clone(), AtomicU32::new(0));
    world.gate.during_recheck(move || {
        if count.fetch_add(1, Ordering::SeqCst) == 0 {
            hub.other_takes("staging", || git.land_other(&[("z.txt", "unread")]));
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(rechecks(&world), [vec!["unit:both".to_owned()], Vec::new()]);
}

/// On December 26, 2026 a cloud landing rechecked for 611 seconds and lost the tip. That time
/// denied it a turn, so it lost the next two passes as well, although each would have found nearly
/// every result in the cache. Here the lost tip changed nothing that the recheck read. The next
/// pass is a turn, so another machine that wants to land during it has to wait.
#[test]
fn a_long_recheck_that_the_new_commits_leave_valid_is_followed_by_a_turn() {
    for (path, tries, passes, turns) in [
        ("z.txt", vec![true, false], 2, 1),
        // The recheck read this one, so it has to run again and gets no turn.
        ("b.txt", vec![true, true, false], 3, 0),
    ] {
        let world = gated();
        world.trees.only_tree.store(true, Ordering::SeqCst);
        let tried = Arc::new(Mutex::new(Vec::new()));
        let (hub, git, slot) = (world.hub.clone(), world.git.clone(), tried.clone());
        let clock = world.clock.clone();
        world.gate.during_recheck(move || {
            let mut tried = slot.lock().unwrap();
            let n = tried.len();
            let won = n < 2 && {
                let path = if n == 0 { path } else { "b.txt" };
                hub.other_takes("staging", || {
                    git.land_other(&[(path, &format!("moved {n}"))]);
                })
            };
            tried.push(won);
            if won {
                clock.advance(611.0);
            }
        });

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(*tried.lock().unwrap(), tries, "{path}");
        assert_eq!(reply.json.as_ref().unwrap()["passes"], passes, "{path}");
        assert_eq!(world.hub.turns_taken(), turns, "{path}");
        assert_eq!(world.hub.holder("staging"), None);
    }
}

#[test]
fn a_turn_keeps_the_landing_tree_of_the_pass_before_it() {
    let world = gated();
    world.add_landing_tree("landing-2");
    let (trees, clock) = (world.trees.clone(), world.clock.clone());
    let (hub, git) = (world.hub.clone(), world.git.clone());
    let at_recheck = Arc::new(Mutex::new(Vec::new()));
    let slot = at_recheck.clone();
    world.gate.during_recheck(move || {
        if other_lands(&hub, &git, slot.lock().unwrap().len() as u32 + 1) {
            clock.advance(SHORT_S);
        }
        let held = trees.held.lock().unwrap();
        slot.lock().unwrap().push(held[0].1.tree.clone());
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let used: Vec<TreeId> = at_recheck.lock().unwrap().clone();
    assert_eq!(used.len(), 2);
    assert_eq!(used[0], used[1]);
    // The turn got the kept tree back, so only the first pass took one from the free list.
    assert_eq!(world.trees.leased.lock().unwrap().len(), 1);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 2);
}

#[test]
fn a_turn_ends_at_its_limit_and_the_landing_goes_on_and_takes_another() {
    let world = gated();
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let leased_to = Arc::new(Mutex::new(Vec::new()));
    let (slot, count) = (leased_to.clone(), AtomicU32::new(0));
    world.gate.during_recheck(move || {
        let n = count.fetch_add(1, Ordering::SeqCst) + 1;
        slot.lock().unwrap().push(hub.holder("staging"));
        if n == 2 {
            // The recheck of the first turn does not end until the turn's limit stops it. The
            // lease is renewed meanwhile by a thread that sleeps in real time, so not here.
            clock.advance(4.0 * 60.0);
            let activity = steps::current().expect("the landing's activity");
            assert!(activity.wait_stop_requested(Duration::from_secs(120)));
        } else if other_lands(&hub, &git, n) {
            clock.advance(SHORT_S);
        }
    });

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!activity.stop_requested());
    assert!(
        reply.text.contains("turn ended after 4 minutes"),
        "{}",
        reply.text
    );
    // The lease was free for the two passes after the first turn. The first of them says nothing
    // about how long a turn needs, and the second was short enough for another.
    let own = Some("m-1:t.1".to_owned());
    assert_eq!(
        *leased_to.lock().unwrap(),
        [None, own.clone(), None, None, own]
    );
    assert_eq!(world.hub.turns_taken(), 2);
    assert_eq!(world.hub.holder("staging"), None);
}

/// Other landings need not wait for a command that reads this landing's checkout.
#[test]
fn a_build_deferred_for_a_reader_ends_the_turn_and_the_recheck_goes_on() {
    let world = gated();
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        if count.fetch_add(1, Ordering::SeqCst) == 0 {
            other_lands(&hub, &git, 1);
            clock.advance(SHORT_S);
            return;
        }
        assert_eq!(hub.holder("staging").as_deref(), Some("m-1:t.1"));
        let reader = "test L-1 (unit) before cleaning build outputs in landing-1";
        let _wait = steps::waiting(crate::build::deferred_wait(reader));
        while hub.holder("staging").is_some() {
            std::thread::yield_now();
        }
        // The limit of the turn no longer applies.
        clock.advance(SHORT_S);
        let activity = steps::current().expect("the landing's activity");
        assert!(!activity.stop_requested());
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn a_failed_recheck_ends_the_turn_before_the_comparison_with_staging() {
    let world = gated();
    // The change fails with the edit that lands during the first pass.
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("unit:both", vec![("a.txt", "mine"), ("b.txt", "other 1")]));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let leased_to = Arc::new(Mutex::new(Vec::new()));
    let slot = leased_to.clone();
    world.gate.during_recheck(move || {
        let holder = hub.holder("staging");
        let mut seen = slot.lock().unwrap();
        seen.push(holder);
        if seen.len() == 1 {
            other_lands(&hub, &git, 1);
            clock.advance(SHORT_S);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    // The third run is the comparison, without the lease.
    let own = Some("m-1:t.1".to_owned());
    assert_eq!(*leased_to.lock().unwrap(), [None, own, None]);
    assert!(world.git.pushes().is_empty());
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}

#[test]
fn a_turn_ends_when_no_landing_tree_is_free_within_30_seconds() {
    let mut world = gated();
    let rechecks = others_land_during_rechecks(&world, SHORT_S);
    // As the first turn begins, the tree kept for it goes to another landing, which gives it
    // back once the turn has ended.
    let taken: Arc<Mutex<Option<GateTree>>> = Arc::default();
    let (trees, hub, clock) = (world.trees.clone(), world.hub.clone(), world.clock.clone());
    let slot = taken.clone();
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        if hub.holder("staging").is_none()
            && let Some(tree) = slot.lock().unwrap().take()
        {
            trees.landing.lock().unwrap().push(tree);
        }
    });
    let (trees, slot) = (world.trees.clone(), taken.clone());
    let first = AtomicBool::new(true);
    world.hub.on_acquire(move |said| {
        if said["turn"] == true && first.swap(false, Ordering::SeqCst) {
            *slot.lock().unwrap() = trees.held.lock().unwrap().pop().map(|(_, tree)| tree);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert!(
        reply
            .text
            .contains("turn ended because no landing tree is free within 30 seconds"),
        "{}",
        reply.text
    );
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // The first turn rechecked nothing. The pass after it lost again, and the next turn won.
    assert_eq!(*rechecks.lock().unwrap(), [true, true, false]);
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn a_landing_that_waits_for_a_turn_says_whose_it_is() {
    let world = gated();
    let said = serde_json::json!({ "ticket": "t.9", "turn": true, "lost": 2 });
    world.hub.acquired.lock().unwrap().push(said);
    let until = world.clock.now().plus_seconds(20.0);
    world
        .hub
        .leases
        .lock()
        .unwrap()
        .insert("staging".to_owned(), ("m-2:t.9".to_owned(), until));
    // The landing whose turn it is pushes while this one waits.
    let (git, steps_seen) = (world.git.clone(), Arc::new(Mutex::new(Vec::new())));
    let (clock, slot) = (world.clock.clone(), steps_seen.clone());
    let mut world = world;
    let once = AtomicU32::new(0);
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        if once.fetch_add(1, Ordering::SeqCst) == 0 {
            git.land_other(&[("b.txt", "theirs")]);
        }
        slot.lock()
            .unwrap()
            .extend(steps::current().expect("the landing's activity").waits());
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let whose = "the turn of t.9, which has lost 2 passes";
    assert!(
        steps_seen.lock().unwrap().iter().any(|w| w.contains(whose)),
        "{:?}",
        steps_seen.lock().unwrap()
    );
    assert!(
        reply.text.contains(&format!("during {whose}")),
        "{}",
        reply.text
    );
}

#[test]
fn a_landings_turn_is_marked_for_the_scheduler_until_it_ends() {
    let mut world = gated();
    let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
    Arc::get_mut(&mut world.landing).unwrap().emergency_db = Some(db.clone());
    let marked = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let (slot, seen_db) = (marked.clone(), db.clone());
    let ticket = "t.1".parse().unwrap();
    world.gate.during_recheck(move || {
        let conn = seen_db.lock().unwrap();
        let mut seen = slot.lock().unwrap();
        seen.push(crate::land::turn_cores::has_turn(
            &conn,
            clock.now(),
            &ticket,
        ));
        if other_lands(&hub, &git, seen.len() as u32) {
            clock.advance(SHORT_S);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*marked.lock().unwrap(), [false, true]);
    let (now, ticket) = (world.clock.now(), "t.1".parse().unwrap());
    assert!(!crate::land::turn_cores::has_turn(
        &db.lock().unwrap(),
        now,
        &ticket
    ));
}

/// The gate policy the world's daemon runs, as a committed `ignite.toml` states it.
const POLICY: &str = r#"
[repository]
remote = "origin"
staging = "staging"
master = "master"
trees = "trees"
checks = "checks"
[hub]
url = "http://localhost:1"
project = "test"
[gate]
threshold = 0.004
cap = 400
[machine.local]
ticket_trees = 2
landing_trees = 1
"#;

/// Another machine lands `text` as `ignite.toml`.
fn commit_policy(git: &TestGit, text: &str) {
    let blob = Oid::new(hex(text)).unwrap();
    git.texts.lock().unwrap().insert(blob, text.to_owned());
    git.land_other(&[("ignite.toml", text)]);
}

fn switched() -> String {
    POLICY.replace("threshold = 0.004", "threshold = 0.005")
}

/// The times the gate ran.
fn gates(world: &World) -> usize {
    world.gate.judged.lock().unwrap().len()
}

fn refused_for_policy(world: &World, exit: Exit, text: &str) {
    assert_eq!(exit, Exit::Conflict, "{text}");
    assert!(text.contains("candidate policy changed"), "{text}");
    assert!(world.git.pushes().is_empty());
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn a_policy_switch_during_the_gate_ends_it_before_any_replay() {
    let world = in_verdict_mode(world());
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let git = world.git.clone();
    let ended = Arc::new(AtomicBool::new(false));
    let saw = ended.clone();
    world.queue_hook(move || {
        commit_policy(&git, &switched());
        let activity = steps::current().expect("the landing's activity");
        // Only a hang ends this wait without a stop.
        let stopped = activity.wait_stop_requested(Duration::from_secs(120));
        saw.store(stopped, Ordering::SeqCst);
    });

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    refused_for_policy(&world, reply.exit, &reply.text);
    assert!(ended.load(Ordering::SeqCst), "the gate was never stopped");
    assert!(!activity.stop_requested());
    assert_eq!(gates(&world), 1);
    assert!(world.hub.acquired.lock().unwrap().is_empty());
}

/// Lands with the policy switched during the gate, outside an activity, so that no watcher ends
/// the gate and only the next boundary can find the switch.
fn switched_during_an_unwatched_gate(world: &World) {
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let git = world.git.clone();
    world.queue_hook(move || commit_policy(&git, &switched()));

    let reply = world.land_as("tree-01", "local_a");

    refused_for_policy(world, reply.exit, &reply.text);
    assert_eq!(gates(world), 1);
}

#[test]
fn a_verdict_landing_that_knows_of_a_switch_takes_no_lease_for_its_push() {
    let world = in_verdict_mode(world());
    switched_during_an_unwatched_gate(&world);
    assert!(world.hub.acquired.lock().unwrap().is_empty());
}

#[test]
fn a_strict_landing_that_knows_of_a_switch_runs_no_second_gate() {
    switched_during_an_unwatched_gate(&world());
}

#[test]
fn a_policy_switch_during_the_recheck_still_prevents_the_push() {
    let world = gated();
    let git = world.git.clone();
    world
        .gate
        .during_recheck(move || commit_policy(&git, &switched()));

    let reply = world.land_as("tree-01", "local_a");

    refused_for_policy(&world, reply.exit, &reply.text);
    assert_eq!(rechecks(&world), [vec!["unit:both".to_owned()]]);
}

#[test]
fn a_commit_that_keeps_the_policy_does_not_restart_the_gate() {
    let world = in_verdict_mode(world());
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let git = world.git.clone();
    world.queue_hook(move || commit_policy(&git, POLICY));

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(gates(&world), 1);
    assert_eq!(world.git.pushes().len(), 1);
}

/// `t.2` rechecks for `seconds` and then waits for the protected `t.1`, which it conflicts with.
/// `staging` moves in the third pause, which ends its first pass, and in the sixth, while the
/// second pass waits. `t.1` ends in the ninth. Another machine tries to land during the recheck
/// that follows. Returns the holder of the lease during each recheck.
fn advances_twice_during_protection(seconds: f64) -> (World, Arc<Mutex<Vec<Option<String>>>>) {
    let mut world = blocked(true);
    let (hub, git) = (world.hub.clone(), world.git.clone());
    in_each_pause(&mut world, move |n| {
        assert_eq!(hub.holder("staging"), None);
        if n == 2 || n == 5 {
            assert!(other_lands(&hub, &git, n));
        }
        if n == 8 {
            let landing = Timestamp::EPOCH;
            ask(&hub, "t.1", ProtectionStep::End { landing });
        }
    });
    let holders = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let (slot, commit) = (holders.clone(), head(&world, "tree-01"));
    world.gate.during_recheck(move || {
        let holder = hub.holder("staging");
        let mut seen = slot.lock().unwrap();
        seen.push(holder);
        match seen.len() {
            1 => {
                clock.advance(seconds);
                // `t.1` renews its protection meanwhile.
                let landing = Timestamp::EPOCH;
                let commit = commit.clone();
                ask(&hub, "t.1", ProtectionStep::Protect { landing, commit });
            }
            2 if other_lands(&hub, &git, 20) => clock.advance(seconds),
            _ => {}
        }
    });
    (world, holders)
}

/// The turn that the lost pass earned begins after the wait, so the commit that would have moved
/// the tip a third time cannot, and the checks run once more and not twice.
#[test]
fn a_landing_takes_its_turn_after_the_wait_for_a_protected_one() {
    let (world, holders) = advances_twice_during_protection(SHORT_S);
    // The tip moves once more just as the lease is asked for.
    let (git, first) = (world.git.clone(), AtomicBool::new(true));
    world.hub.on_acquire(move |said| {
        if said["ticket"] == "t.2" && first.swap(false, Ordering::SeqCst) {
            git.land_other(&[("b.txt", "as the turn began")]);
        }
    });

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    let own = Some("m-1:t.2".to_owned());
    assert_eq!(*holders.lock().unwrap(), [None, own]);
    assert_eq!(world.hub.turns_taken(), 1);
    // The check passed on the very commit that was pushed.
    let runs = world.gate.checks_runs.lock().unwrap();
    assert_eq!(runs[1].1, ["unit:both"]);
    let pushes = world.git.pushes();
    let checked = world.git.repo.lock().unwrap().checked_out[&runs[1].0].clone();
    assert_eq!(checked, pushes[0].1);
    assert_eq!(world.hub.holder("staging"), None);
}

#[test]
fn a_long_recheck_after_the_wait_for_a_protected_landing_runs_without_the_lease() {
    let (world, holders) = advances_twice_during_protection(LONG_S);

    let reply = world.land_as("tree-02", "local_b");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // Another landing got the lease during the second recheck, so a third one was needed.
    assert_eq!(*holders.lock().unwrap(), [None, None, None]);
    assert!(reply.text.contains("in pass 3 ("), "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}
