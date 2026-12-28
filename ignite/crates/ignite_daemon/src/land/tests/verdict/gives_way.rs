//! A landing that waits for the `staging` lease gives its landing tree to one that waits for a
//! tree, and takes no turn before it has rechecked in a tree again (see `land::kept_tree`).

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::tickets::{LeaseOp, LeaseReply};
use ignite_core::traits::{Clock, Hub};

use super::super::fakes::LeaseHub;
use super::turn::{gated, other_lands};
use super::{base_of, in_verdict_mode, store_verdict, world};
use crate::checks::tip_test_runner;
use crate::land::env::LandTrees;
use crate::tip::{CheckTipWork, RoundTree, TipWork, TreeWait};

/// A recheck that fits in a turn, which its landing may then take after one lost pass.
const SHORT_S: f64 = 60.0;
/// A recheck too long for a turn.
const LONG_S: f64 = 241.0;

/// Another landing takes the lease and holds it until the test removes it. This one is
/// `position`th in the queue.
fn lease_busy(hub: &LeaseHub, position: u32) {
    let until = hub.clock.now().plus_seconds(1.0e6);
    let busy = ("m-2:busy".to_owned(), until);
    hub.leases
        .lock()
        .unwrap()
        .insert("staging".to_owned(), busy);
    *hub.position.lock().unwrap() = Some(position);
}

fn lease_free(hub: &LeaseHub) {
    hub.leases.lock().unwrap().remove("staging");
}

/// The machine has one landing tree, which `t.1` keeps while it is fifth in the queue for
/// the lease. `t.2` waits for a tree. It gets that one and lands, and then `t.1` does.
#[test]
fn a_landing_far_back_in_the_queue_gives_its_tree_to_one_that_waits_and_both_land() {
    let mut world = gated();
    world.hold("tree-02", "t.2", "local_b", &[("b.txt", "yours")]);
    world.git.land_other(&[("a.txt", "theirs")]);
    let runs = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let slot = runs.clone();
    world.gate.during_recheck(move || {
        let mut runs = slot.lock().unwrap();
        runs.push(hub.holder("staging"));
        if runs.len() == 1 {
            assert!(other_lands(&hub, &git, 1));
            clock.advance(SHORT_S);
            lease_busy(&hub, 5);
        }
    });
    // The first pause of `t.1` lets `t.2` begin, and lasts until `t.2` has found no tree. The
    // second lasts until `t.2` has landed.
    let (start, started) = mpsc::channel::<()>();
    let (no_tree, found_no_tree) = mpsc::channel::<()>();
    let (landed, has_landed) = mpsc::channel::<()>();
    let first = thread::current().id();
    let (hub, clock) = (world.hub.clone(), world.clock.clone());
    let waits = Mutex::new((found_no_tree, has_landed, 0));
    let (no_tree, start) = (Mutex::new(no_tree), Mutex::new(start));
    // `t.2` asks again for a tree once `t.1` has given its own up.
    let trees = world.trees.clone();
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        if thread::current().id() == first {
            let mut waits = waits.lock().unwrap();
            waits.2 += 1;
            match waits.2 {
                1 => {
                    start.lock().unwrap().send(()).unwrap();
                    waits.0.recv().unwrap();
                }
                2 => waits.1.recv().unwrap(),
                n => panic!("t.1 paused {n} times"),
            }
        } else if trees.replay_waits() {
            no_tree.lock().unwrap().send(()).unwrap();
            while trees.landing.lock().unwrap().is_empty() {
                thread::yield_now();
            }
        } else {
            lease_free(&hub);
        }
    });

    let (one, two) = thread::scope(|scope| {
        let world = &world;
        let two = scope.spawn(move || {
            started.recv().unwrap();
            let reply = world.land_as("tree-02", "local_b");
            landed.send(()).unwrap();
            reply
        });
        let one = world.land_as("tree-01", "local_a");
        (one, two.join().unwrap())
    });

    assert_eq!(two.exit, Exit::Success, "{}", two.text);
    assert_eq!(one.exit, Exit::Success, "{}", one.text);
    let landings = world.landings();
    let order: Vec<_> = landings.iter().map(|l| l.ticket.as_str()).collect();
    assert_eq!(order, ["t.2", "t.1"]);
    // A lost pass, the recheck of `t.2` while another landing held the lease, and one more of
    // `t.1`, none of them in a turn.
    let busy = Some("m-2:busy".to_owned());
    assert_eq!(*runs.lock().unwrap(), [None, busy, None]);
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}

/// `t.1` gives its tree up while it is third in the queue for its turn. Next in the queue, it has
/// no tree, so it leaves the queue and rechecks without the lease. Having lost that pass as
/// well, it keeps its tree until its turn, although a landing still waits for one.
#[test]
fn a_landing_that_gave_its_tree_up_rechecks_before_its_turn_and_gives_none_up_again() {
    let mut world = gated();
    let runs = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let slot = runs.clone();
    world.gate.during_recheck(move || {
        let mut runs = slot.lock().unwrap();
        runs.push(hub.holder("staging"));
        if runs.len() == 4 {
            return;
        }
        lease_free(&hub);
        assert!(other_lands(&hub, &git, runs.len() as u32));
        clock.advance(SHORT_S);
        // The lease of the push goes to another landing. This one queues for its turn from the
        // second lost pass on.
        hub.steal_after_acquire.store(true, Ordering::SeqCst);
        *hub.position.lock().unwrap() = Some(3);
    });
    let waiter = "m-1:t.9:replay".to_owned();
    world.trees.landing_waiters.lock().unwrap().push(waiter);
    let free = Arc::new(Mutex::new(Vec::new()));
    let (hub, clock, trees) = (world.hub.clone(), world.clock.clone(), world.trees.clone());
    let slot = free.clone();
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |seconds| {
        clock.advance(seconds);
        let mut free = slot.lock().unwrap();
        free.push(trees.landing.lock().unwrap().len());
        // In the wait for each of the two turns, it is next after the first pause.
        *hub.position.lock().unwrap() = Some(1);
        if free.len() == 3 {
            lease_free(&hub);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let (thief, own) = (Some("thief".to_owned()), Some("m-1:t.1".to_owned()));
    assert_eq!(*runs.lock().unwrap(), [None, thief.clone(), thief, own]);
    assert_eq!(*world.hub.left.lock().unwrap(), ["m-1:t.1"]);
    // Its tree was free during the first of the two waits only.
    assert_eq!(*free.lock().unwrap(), [1, 0, 0]);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}

/// Takes the lease for the join of a shipped train on `machine`, as `tip::train` does.
fn join_takes_lease(hub: &LeaseHub, machine: &str) {
    lease_free(hub);
    let said = serde_json::json!({"machine": machine, "commit": "abcd", "class": "train"});
    let op = LeaseOp::Acquire {
        holder: format!("{machine}:reconcile:1"),
        ttl_s: 1_000_000,
        payload: Some(said),
        no_queue: false,
        lost: None,
    };
    assert!(matches!(
        hub.lease("staging", op).unwrap(),
        LeaseReply::Held(_)
    ));
    *hub.position.lock().unwrap() = Some(1);
}

/// The machine's only landing tree is kept by the landing that is next in the queue when a
/// train's join gets the lease and needs a tree for its gate. The join gets that tree and lands,
/// and then a second one does, although the landing gave its tree up only one pass before. The
/// landing rechecks after each and lands too.
#[test]
fn a_join_with_the_lease_gets_the_tree_of_the_next_landing_and_both_land() {
    let mut world = gated();
    let (ctx, checks) = tip_test_runner();
    let work = Arc::new(CheckTipWork {
        checks,
        trees: world.trees.clone(),
        landing_trees: 1,
        tree_wait: TreeWait::default(),
        round_tree: RoundTree::default(),
    });
    let runs = Arc::new(Mutex::new(Vec::new()));
    let joins = Arc::new(Mutex::new(Vec::new()));
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let (trees, slot, begun) = (world.trees.clone(), runs.clone(), joins.clone());
    world.gate.during_recheck(move || {
        let mut runs = slot.lock().unwrap();
        runs.push(hub.holder("staging"));
        let n = u32::try_from(runs.len()).unwrap();
        if n > 2 {
            return;
        }
        assert!(other_lands(&hub, &git, n));
        clock.advance(SHORT_S);
        join_takes_lease(&hub, "m-1");
        let (work, ctx, tip) = (work.clone(), ctx.clone(), git.tip_now());
        begun
            .lock()
            .unwrap()
            .push(thread::spawn(move || work.staging_gate(&ctx, &tip, &|| ())));
        while !trees.replay_waits() {
            thread::yield_now();
        }
    });
    let (hub, git) = (world.hub.clone(), world.git.clone());
    let pauses = Arc::new(AtomicU32::new(0));
    let count = pauses.clone();
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |_| {
        let n = count.fetch_add(1, Ordering::SeqCst) + 1;
        let join = joins.lock().unwrap().pop().expect("a join under way");
        let gated = join.join().unwrap().unwrap();
        assert!(gated.is_some(), "the join's gate passed");
        git.land_other(&[("b.txt", &format!("join {n}"))]);
        lease_free(&hub);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(pauses.load(Ordering::SeqCst), 2, "both joins landed");
    // The landing rechecked after each join, and never skipped its checks.
    assert!(runs.lock().unwrap().len() >= 3);
    assert_eq!(world.hub.holder("staging"), None);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}

/// A join on another machine cannot use this machine's trees, so the landing that is next keeps
/// its own although a landing waits for one.
#[test]
fn a_landing_that_is_next_keeps_its_tree_from_a_join_on_another_machine() {
    let mut world = gated();
    let waiter = "m-1:t.9:replay".to_owned();
    world.trees.landing_waiters.lock().unwrap().push(waiter);
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        if count.fetch_add(1, Ordering::SeqCst) == 0 {
            assert!(other_lands(&hub, &git, 1));
            clock.advance(SHORT_S);
            join_takes_lease(&hub, "m-2");
        }
    });
    let (hub, trees) = (world.hub.clone(), world.trees.clone());
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |_| {
        assert!(trees.landing.lock().unwrap().is_empty());
        lease_free(&hub);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
}

/// Nobody waits for a tree, so a landing far back in the queue keeps its own.
#[test]
fn a_landing_keeps_its_tree_while_no_other_one_waits_for_a_tree() {
    let mut world = gated();
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let n = count.fetch_add(1, Ordering::SeqCst) + 1;
        if other_lands(&hub, &git, n) {
            clock.advance(SHORT_S);
        }
        if n == 1 {
            lease_busy(&hub, 5);
        }
    });
    let (hub, trees) = (world.hub.clone(), world.trees.clone());
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |_| {
        assert!(trees.landing.lock().unwrap().is_empty());
        lease_free(&hub);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 2);
}

/// A landing whose recheck is too long for a turn has only its push left while it waits for the
/// lease, so it gives its tree up in each pass that another landing waits for one.
#[test]
fn a_landing_that_takes_no_turn_gives_its_tree_up_after_every_pass() {
    let mut world = gated();
    let waiter = "m-1:t.9:replay".to_owned();
    world.trees.landing_waiters.lock().unwrap().push(waiter);
    let (hub, clock) = (world.hub.clone(), world.clock.clone());
    let count = AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let n = count.fetch_add(1, Ordering::SeqCst) + 1;
        if n <= 3 {
            clock.advance(LONG_S);
            lease_busy(&hub, 3);
        }
    });
    let free = Arc::new(Mutex::new(Vec::new()));
    let (hub, trees, slot) = (world.hub.clone(), world.trees.clone(), free.clone());
    let git = world.git.clone();
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |_| {
        let trees = trees.landing.lock().unwrap().len();
        let mut free = slot.lock().unwrap();
        free.push(trees);
        lease_free(&hub);
        // The landing that had the lease moves the tip as it gives it back.
        assert!(other_lands(&hub, &git, u32::try_from(free.len()).unwrap()));
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(*free.lock().unwrap(), [1, 1, 1]);
    assert_eq!(world.hub.turns_taken(), 0);
}

/// The first two passes have nothing to recheck, so they keep no tree. The commit that moves the
/// tip during the second overlaps the change, so the turn has a check to run. It ends before a
/// tree is leased and built.
#[test]
fn a_turn_without_a_kept_tree_ends_before_its_checks_run() {
    let mut world = in_verdict_mode(world());
    world.ctx.config.land.recheck_on_overlap = vec!["unit:both".parse().unwrap()];
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    store_verdict(&world, &base_of(&world));
    let (git, count) = (world.git.clone(), AtomicU32::new(0));
    world
        .hub
        .on_acquire(move |_| match count.fetch_add(1, Ordering::SeqCst) {
            0 => git.land_other(&[("c.txt", "other")]),
            1 => git.land_other(&[("a.txt", "other")]),
            _ => {}
        });
    let runs = Arc::new(Mutex::new(Vec::new()));
    let (hub, slot) = (world.hub.clone(), runs.clone());
    world
        .gate
        .during_recheck(move || slot.lock().unwrap().push(hub.holder("staging")));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(*runs.lock().unwrap(), [None]);
    assert_eq!(world.trees.landing.lock().unwrap().len(), 1);
}
