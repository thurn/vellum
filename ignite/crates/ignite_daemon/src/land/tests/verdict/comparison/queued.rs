//! Comparisons waiting for a landing tree.

use super::*;

/// Occupies every landing tree, runs `during_wait` on the first tree-wait pause, then frees them.
fn pause_while_trees_busy(
    world: &mut World,
    tip: &Commit,
    during_wait: impl Fn() + Send + Sync + 'static,
) -> usize {
    let mut busy = Vec::new();
    while let Some(tree) = world
        .trees
        .lease_landing(&format!("other {}", busy.len()), tip)
        .unwrap()
    {
        busy.push(tree);
    }
    let leased_before = world.trees.leased.lock().unwrap().len();
    let (trees, clock, tip) = (world.trees.clone(), world.clock.clone(), tip.clone());
    let freed = std::sync::Mutex::new(busy);
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: world.landing.records.clone(),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| {
            assert!(trees.replay_waits());
            clock.advance(seconds);
            during_wait();
            for tree in freed.lock().unwrap().drain(..) {
                trees.release_landing(&tree.tree, Some(&tip)).unwrap();
            }
        }),
        emergency_db: None,
    });
    leased_before
}

#[test]
fn a_queued_comparison_resolved_while_waiting_skips_its_replay_and_leaves_the_tree_free() {
    for same_base in [true, false] {
        let (mut world, bad) = broken_on_staging();
        if !same_base {
            world.git.land_other(&[("c.txt", "unrelated")]);
        }
        let tip = world.git.tip_now();
        let (hub, git, ctx, at) = (world.hub.clone(), world.git.clone(), world.ctx.clone(), bad);
        let leased_before = pause_while_trees_busy(&mut world, &tip, move || {
            if same_base {
                open_regression_in(&hub, &at, &[]);
            } else {
                record_compared(&hub, &git, &ctx, &at, Outcome::Fail, &["b.txt"]);
            }
        });
        let reply = land(&world, "mine");
        assert_eq!(reply.exit, Exit::Success, "{same_base}: {}", reply.text);
        assert_eq!(runs(&world), 0, "{same_base}");
        assert_eq!(world.trees.leased.lock().unwrap().len(), leased_before);
        assert!(!world.trees.replay_waits(), "{same_base}");
        assert!(world.trees.lease_landing("next", &tip).unwrap().is_some());
    }
}

#[test]
fn a_queued_comparison_at_a_different_base_without_applicable_evidence_still_replays() {
    let mut world = own_fault();
    let old = world.git.tip_now();
    world.git.land_other(&[("lib/deep/b.txt", "later")]);
    let tip = world.git.tip_now();
    let (hub, git, ctx) = (world.hub.clone(), world.git.clone(), world.ctx.clone());
    let leased_before = pause_while_trees_busy(&mut world, &tip, move || {
        record_compared(&hub, &git, &ctx, &old, Outcome::Pass, &["lib"]);
    });
    let reply = land(&world, "bad");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(runs(&world), 1);
    assert_eq!(world.trees.leased.lock().unwrap().len(), leased_before + 1);
    assert!(!world.trees.replay_waits());
}
