//! Landings that change Ignite's own source go one after another (see `crate::land::queue`).

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use ignite_core::config::LandMode;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::leases::RELEASE_QUEUE;
use ignite_core::protocol::tickets::{LeaseOp, LeaseReply, Operation};
use ignite_core::traits::Clock as _;

use super::protection::in_each_pause;
use super::races::{CORE, IGNITE_B, cloud_ignite_change_with, comments, judged};
use super::{World, world};
use crate::land::tests::fakes::LeaseHub;

// These build and unpack a pack with the Unix fixture's shell, `tar` and `zstd`.
#[cfg(unix)]
mod packed;

/// A verdict-mode world in which `t.1`, in `tree-01`, changes Ignite's own source.
fn ignite_change() -> World {
    let checks = vec![("rel:smoke", vec![CORE, IGNITE_B])];
    Arc::try_unwrap(cloud_ignite_change_with(checks))
        .ok()
        .unwrap()
}

/// The landing of `t.9` on another machine asks for its turn. Returns whether it has it.
fn other_asks(hub: &LeaseHub) -> bool {
    use ignite_core::traits::Hub as _;
    let op = LeaseOp::Acquire {
        holder: "m-2:t.9".to_owned(),
        ttl_s: 180,
        payload: Some(serde_json::json!({"ticket": "t.9"})),
        no_queue: false,
        lost: Some(0),
    };
    matches!(hub.lease(RELEASE_QUEUE, op).unwrap(), LeaseReply::Held(_))
}

fn other_ends(hub: &LeaseHub) {
    use ignite_core::traits::Hub as _;
    let op = LeaseOp::Release {
        holder: "m-2:t.9".to_owned(),
        if_revision: None,
    };
    hub.lease(RELEASE_QUEUE, op).unwrap();
}

/// The second landing asks while the gate of the first runs. It used to gate beside it, and its
/// pass was worthless once the first one landed.
#[test]
fn a_second_ignite_landing_waits_for_the_first_and_loses_no_pass_to_it() {
    let mut world = ignite_change();
    world.hold("tree-02", "t.2", "local_b", &[(IGNITE_B, "theirs")]);
    let (waits, waiting) = mpsc::channel();
    let (landed, first_landed) = mpsc::channel::<()>();
    let first_landed = Mutex::new(first_landed);
    // Only the second landing pauses, and it asks again once the first has ended.
    Arc::get_mut(&mut world.landing).unwrap().pause = Arc::new(move |_| {
        let _ = waits.send(());
        let _ = first_landed.lock().unwrap().recv();
    });
    let world = Arc::new(world);
    let second = Arc::new(Mutex::new(None));
    let (other, slot) = (world.clone(), second.clone());
    world.queue_hook(move || {
        let lands = other.clone();
        *slot.lock().unwrap() = Some(std::thread::spawn(move || {
            lands.land_as("tree-02", "local_b")
        }));
        waiting.recv().unwrap();
        // It waits before it takes a tree or runs a check.
        assert!(other.trees.leased.lock().unwrap().is_empty());
        assert_eq!(other.gate.judged.lock().unwrap().len(), 1);
    });

    let first = world.land_as("tree-01", "local_a");
    drop(landed);
    let second = second.lock().unwrap().take().unwrap().join().unwrap();

    for reply in [&first, &second] {
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert!(!reply.text.contains("in pass 2"), "{}", reply.text);
    }
    assert_eq!(judged(&world).len(), 2);
    assert_eq!(world.git.pushes().len(), 2);
    assert_eq!(world.hub.holder(RELEASE_QUEUE), None);
}

#[test]
fn a_dead_holder_of_the_release_queue_is_waited_out_until_its_lease_expires() {
    let world = ignite_change();
    assert!(other_asks(&world.hub));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).len(), 1);
    assert!(
        reply.text.contains("180 s in the release queue"),
        "{}",
        reply.text
    );
    assert_eq!(world.hub.holder(RELEASE_QUEUE), None);
}

#[test]
fn a_cloud_landing_reports_a_long_release_queue_wait_while_the_holder_is_live() {
    let mut world = ignite_change();
    let hub = world.hub.clone();
    assert!(other_asks(&hub));
    let (applied, posted) = mpsc::channel();
    *hub.batch_applied.lock().unwrap() = Some(applied);
    let posted = Mutex::new(posted);
    in_each_pause(&mut world, move |n| {
        // With ten-second pauses, renew at 100, 200 and 300 seconds to keep the holder live.
        if matches!(n, 9 | 19 | 29) {
            assert!(other_asks(&hub));
        }
        if matches!(n, 6 | 36) {
            // The poll loop has reached the next pause even if the comment is still in flight.
            posted.lock().unwrap().recv().unwrap();
        }
        if n == 36 {
            assert_eq!(hub.holder(RELEASE_QUEUE).as_deref(), Some("m-2:t.9"));
            let posted: Vec<_> = hub
                .hub
                .batches()
                .into_iter()
                .flat_map(|batch| batch.ops)
                .filter_map(|op| match op {
                    Operation::Comment { id, text } => Some((id, text)),
                    _ => None,
                })
                .collect();
            assert_eq!(posted.len(), 2, "{posted:?}");
            for ((id, text), seconds) in posted.iter().zip([60, 360]) {
                assert_eq!(id, "t.1");
                assert!(
                    text.contains(&format!(
                        "has waited {seconds} s in the release queue, in which it is the turn of t.9"
                    )),
                    "{text}"
                );
            }
            other_ends(&hub);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["landing"]["release_queue_s"], 370.0);
}

#[test]
fn a_cloud_landing_posts_no_comment_for_a_short_release_queue_wait() {
    let mut world = ignite_change();
    let hub = world.hub.clone();
    assert!(other_asks(&hub));
    in_each_pause(&mut world, move |_| other_ends(&hub));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(comments(&world).is_empty());
    assert_eq!(reply.json.unwrap()["landing"]["release_queue_s"], 10.0);
}

#[test]
fn a_landing_that_changes_no_ignite_source_never_waits_for_the_release_queue() {
    for mode in [LandMode::Verdict, LandMode::Strict] {
        let mut world = world();
        world.ctx.config.land.mode = mode;
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
        in_each_pause(&mut world, |_| panic!("the landing waited"));
        assert!(other_asks(&world.hub));

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        assert_eq!(
            world.hub.holder(RELEASE_QUEUE),
            Some("m-2:t.9".to_owned()),
            "the landing left the queue alone"
        );
    }
}

/// A container that was frozen during its gate finds another landing's turn begun. It gives its
/// landing tree back while it waits, and its next comment names the landing it waited for.
#[test]
fn a_landing_whose_turn_expired_waits_without_its_tree_and_says_for_whom() {
    let mut world = ignite_change();
    // Something landed before the landing started, so its first pass takes a landing tree.
    world.git.land_other(&[("c.txt", "before")]);
    let (hub, git, trees) = (world.hub.clone(), world.git.clone(), world.trees.clone());
    let paused = Arc::new(AtomicUsize::new(0));
    let count = paused.clone();
    in_each_pause(&mut world, move |n| {
        count.fetch_add(1, Ordering::SeqCst);
        assert!(trees.held.lock().unwrap().is_empty());
        assert_eq!(hub.holder("staging"), None);
        if n == 1 {
            git.land_other(&[(IGNITE_B, "the other landing")]);
            other_ends(&hub);
        }
    });
    let world = Arc::new(world);
    let during = world.clone();
    world.queue_hook(move || {
        assert!(!other_asks(&during.hub));
        during.clock.advance(200.0);
        assert!(other_asks(&during.hub));
        during.git.land_other(&[(IGNITE_B, "meanwhile")]);
    });
    // The second pass loses the tip as well, so that it is commented on.
    let during = world.clone();
    world.queue_hook(move || during.git.land_other(&[(IGNITE_B, "again")]));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(paused.load(Ordering::SeqCst), 2);
    let posted = comments(&world);
    assert!(
        posted[1].contains("s in the release queue for the landing of t.9) took"),
        "{posted:?}"
    );
}

/// Holds the first gate of `world` for 30 minutes, until the landing asks to give its turn back,
/// which it must do during the gate. Then `then` runs, still during the gate.
fn gate_past_the_limit(world: &Arc<World>, then: impl FnOnce(&World) + Send + 'static) {
    let (asked, releases) = mpsc::channel();
    *world.hub.release_asked.lock().unwrap() = Some(asked);
    let during = world.clone();
    world.queue_hook(move || {
        // Stands for the renewals, which run by real time: only a release frees the lease.
        let kept = during.clock.now().plus_seconds(24.0 * 3600.0);
        during
            .hub
            .leases
            .lock()
            .unwrap()
            .get_mut(RELEASE_QUEUE)
            .unwrap()
            .1 = kept;
        during.clock.advance(30.0 * 60.0);
        // A hang guard only.
        let lease = releases.recv_timeout(std::time::Duration::from_secs(120));
        assert_eq!(lease.as_deref(), Ok(RELEASE_QUEUE));
        then(&during);
    });
}

#[test]
fn a_turn_past_30_minutes_passes_to_the_next_landing_and_its_pass_still_lands() {
    let world = Arc::new(ignite_change());
    gate_past_the_limit(&world, |world| {
        assert!(other_asks(&world.hub));
        world.clock.advance(31.0 * 60.0);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).len(), 1);
    assert_eq!(world.git.pushes().len(), 1);
    assert!(reply.text.contains("30-minute limit"), "{}", reply.text);
}

#[test]
fn a_pass_after_the_limit_that_loses_the_tip_queues_behind_the_next_landing() {
    let mut world = ignite_change();
    let hub = world.hub.clone();
    let paused = Arc::new(AtomicUsize::new(0));
    let count = paused.clone();
    in_each_pause(&mut world, move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        other_ends(&hub);
    });
    let world = Arc::new(world);
    gate_past_the_limit(&world, |world| {
        assert!(other_asks(&world.hub));
        world.git.land_other(&[(IGNITE_B, "meanwhile")]);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(paused.load(Ordering::SeqCst), 1);
    assert_eq!(judged(&world).len(), 2);
    let posted = comments(&world);
    assert!(posted[0].contains("30-minute limit"), "{posted:?}");
}

/// The hub does not answer when the lease is given back, and nobody waits for it.
#[test]
fn a_turn_that_cannot_be_given_back_at_the_limit_holds_nothing_up() {
    let world = Arc::new(ignite_change());
    *world.hub.unanswered.lock().unwrap() =
        Some(Box::new(|op| matches!(op, LeaseOp::Release { .. })));
    gate_past_the_limit(&world, |world| {
        *world.hub.unanswered.lock().unwrap() = None;
        world.git.land_other(&[(IGNITE_B, "meanwhile")]);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).len(), 2);
    assert_eq!(world.hub.holder(RELEASE_QUEUE), None);
}

#[test]
fn a_turn_of_29_minutes_is_kept_for_the_next_pass() {
    let world = Arc::new(ignite_change());
    let during = world.clone();
    world.queue_hook(move || {
        during.clock.advance(29.0 * 60.0);
        during.git.land_other(&[(IGNITE_B, "meanwhile")]);
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).len(), 2);
    assert!(!reply.text.contains("30-minute limit"), "{}", reply.text);
    let asked = world.hub.acquired.lock().unwrap();
    let turns = asked.iter().filter(|said| said["lease"] == RELEASE_QUEUE);
    assert_eq!(turns.count(), 1);
}

/// The queue saves work and protects nothing, so a hub that is down holds no landing up for long.
#[test]
fn a_landing_goes_on_without_the_release_queue_when_the_hub_does_not_answer() {
    let world = ignite_change();
    let clock = world.clock.clone();
    let began = ignite_core::traits::Clock::now(&*clock);
    *world.hub.unanswered.lock().unwrap() = Some(Box::new(move |_| {
        ignite_core::traits::Clock::now(&*clock).seconds_since(began) < 180.0
    }));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world).len(), 1);
}
