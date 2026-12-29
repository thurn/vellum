//! Whether a landing gates in its ticket tree or in a landing tree.

use ignite_core::ids::Handle;

use super::*;

/// tree-01 holds a build at the tip, the change's rebased commit; landing-1, the only landing
/// tree, holds one a commit behind. Every commit edits `a.txt`, which lies beside `out`.
fn ticket_built_at_the_tip() -> Fixture {
    let f = Fixture::new(1, 3);
    write(&f.repo.join(".worktrees/tree-01"), "out/built", "x");
    write(&f.repo.join(".worktrees/landing-1"), "out/built", "x");
    f.trees
        .record_build(&id("landing-1"), &f.commits[1])
        .unwrap();
    f
}

#[test]
fn the_ticket_tree_builds_less_when_its_build_is_nearer_the_change() {
    let f = ticket_built_at_the_tip();
    let change = ["a.txt".to_owned()];
    assert!(
        f.trees
            .ticket_builds_less(&id("tree-01"), &f.tip(), &f.tip(), &change)
            .unwrap()
    );
    // At the same distance the landing tree is kept, so that it moves nearer the tip.
    assert!(
        !f.trees
            .ticket_builds_less(&id("tree-01"), &f.commits[1], &f.tip(), &change)
            .unwrap()
    );
}

#[test]
fn a_ticket_tree_without_the_build_directory_the_change_wants_builds_more() {
    let f = ticket_built_at_the_tip();
    fs::remove_dir_all(f.repo.join(".worktrees/tree-01/out")).unwrap();
    let change = ["a.txt".to_owned()];
    assert!(
        !f.trees
            .ticket_builds_less(&id("tree-01"), &f.tip(), &f.tip(), &change)
            .unwrap()
    );
}

#[test]
fn with_no_free_landing_tree_the_ticket_tree_is_not_preferred() {
    let f = ticket_built_at_the_tip();
    let _held = f
        .trees
        .lease_landing("tip verification", &f.tip())
        .unwrap()
        .unwrap();
    let change = ["a.txt".to_owned()];
    assert!(
        !f.trees
            .ticket_builds_less(&id("tree-01"), &f.tip(), &f.tip(), &change)
            .unwrap()
    );
}

fn hold_build(f: &Fixture, product: &str, updated_at: &str, at: &Commit) {
    hold_build_in(f, "tree-01", product, updated_at, at);
}

fn hold_build_in(f: &Fixture, tree: &str, product: &str, updated_at: &str, at: &Commit) {
    ignite_store::local::builds::set(
        &f.trees.lock().db,
        &ignite_store::local::rows::Build {
            tree: tree.to_owned(),
            product: product.to_owned(),
            packages: "[]".to_owned(),
            hash: "h1".to_owned(),
            outcome: ignite_store::local::builds::HELD.to_owned(),
            output: None,
            updated_at: updated_at.to_owned(),
            built_commit: Some(at.to_string()),
        },
    )
    .unwrap();
}

/// A ticket tree's row records the commit its lease prebuilt; the checks the ticket runs there
/// record each build's commit only with the build, and the newest of those is what it built.
#[test]
fn a_ticket_tree_has_built_the_commit_of_its_newest_held_build() {
    let f = Fixture::new(1, 3);
    f.trees.record_build(&id("tree-01"), &f.commits[0]).unwrap();
    assert_eq!(
        f.trees.ticket_built(&id("tree-01")).unwrap(),
        Some(f.commits[0].clone())
    );

    hold_build(&f, "client", "2026-12-09T10:00:00.000Z", &f.tip());
    hold_build(&f, "engine", "2026-12-09T09:00:00.000Z", &f.commits[1]);

    assert_eq!(f.trees.ticket_built(&id("tree-01")).unwrap(), Some(f.tip()));
}

#[test]
fn affinity_prefers_a_complete_product_only_at_the_requested_commit() {
    for (packages, current, allowed, chosen) in [
        ("[]", true, true, "tree-02"),
        ("[]", true, false, "tree-01"),
        ("[]", false, true, "tree-01"),
        ("[\"one\"]", true, true, "tree-01"),
    ] {
        let f = Fixture::new(2, 2);
        for tree in ["tree-01", "tree-02"] {
            write(&f.repo.join(".worktrees").join(tree), "out/built", "x");
            f.trees.record_build(&id(tree), &f.tip()).unwrap();
        }
        let commit = if current {
            f.tip()
        } else {
            f.commits[0].clone()
        };
        hold(&f, "tree-02", "bin", packages, &commit);
        let mut request = f.request("T.1", true);
        request.files = vec!["src/lib.rs".into()];
        if allowed {
            request.warm = vec!["bin".into()];
        }
        let Lease::Ready(lease) = f.trees.lease(request).unwrap() else {
            panic!("two free trees")
        };
        assert_eq!(lease.tree, id(chosen));
    }
}

#[test]
fn a_queued_replay_gets_a_released_tree_ahead_of_background_requests() {
    let f = Fixture::with_landing(0, 2, 2);
    let tip = f.tip();
    let first = f.trees.lease_landing("tip round", &tip).unwrap().unwrap();
    let second = f.trees.lease_landing("other land", &tip).unwrap().unwrap();

    // All trees are busy, so the replay queues as a live waiter.
    let replay_handle = Handle::new("L-10").unwrap();
    f.record_handle("L-10", "running");
    assert!(
        f.trees
            .lease_landing_for_replay("local:T1:replay", Some(&replay_handle), &tip, &[])
            .unwrap()
            .is_none()
    );

    assert!(f.trees.replay_waits());

    // One tree frees: fresh background requests (even with keep_free = 0) yield it.
    f.trees.release_landing(&second.tree, Some(&tip)).unwrap();
    assert!(
        f.trees
            .lease_landing("tip round 2", &tip)
            .unwrap()
            .is_none()
    );
    assert!(
        f.trees
            .lease_landing_for_products("tip round 2", None, &tip, &["deps".to_owned()], 0)
            .unwrap()
            .is_none()
    );
    // The tree is there for the replay's next poll, so no other holder has to give one up.
    assert!(!f.trees.replay_waits());
    // One that the replay has not taken by then is kept from it by something else.
    f.clock.advance(31.0);
    assert!(f.trees.replay_waits());

    // The waiting replay claims the released tree and clears its waiter on grant.
    let replay = f
        .trees
        .lease_landing_for_replay("local:T1:replay", Some(&replay_handle), &tip, &[])
        .unwrap()
        .expect("waiting replay receives the released tree");
    assert_eq!(replay.tree, second.tree);
    assert!(!f.trees.replay_waits());

    // After the replay relinquishes the tree, background verification can lease it again.
    f.trees.release_landing(&replay.tree, Some(&tip)).unwrap();
    let bg = f
        .trees
        .lease_landing("tip round 2", &tip)
        .unwrap()
        .expect("background request proceeds once the replay finishes");
    assert_eq!(bg.tree, second.tree);
    drop(first);
}

#[test]
fn a_replaced_replay_request_leaves_the_tree_for_the_other_landing() {
    let f = Fixture::with_landing(0, 1, 2);
    let tip = f.tip();
    let (first, second) = ("local:T1:replay", "local:T2:replay");
    let (one, two) = (Handle::new("L-20").unwrap(), Handle::new("L-21").unwrap());
    for owner in [&one, &two] {
        f.record_handle(owner.as_str(), "running");
    }
    let busy = f
        .trees
        .lease_landing_for("local:T1:gate", &one, &tip)
        .unwrap()
        .unwrap();
    let replay = |holder, owner| {
        f.trees
            .lease_landing_for_replay(holder, Some(owner), &tip, &[])
            .unwrap()
    };
    assert!(replay(first, &one).is_none());
    assert!(replay(second, &two).is_none());
    assert_eq!(f.trees.lock().landing_waiters.len(), 2);

    // The first landing now asks without replay priority. Only the second still needs a yield.
    assert!(
        f.trees
            .lease_landing_for(first, &one, &tip)
            .unwrap()
            .is_none()
    );
    assert_eq!(f.trees.lock().landing_waiters.len(), 1);
    f.trees.release_landing(&busy.tree, Some(&tip)).unwrap();
    assert!(
        !f.trees.replay_waits(),
        "the one free tree covers the remaining waiter"
    );
    assert!(
        f.trees
            .lease_landing_for(first, &one, &tip)
            .unwrap()
            .is_none()
    );

    let tree = replay(second, &two).expect("the waiting landing claims the free tree");
    assert_eq!(tree.tree, busy.tree);
    assert_eq!(f.trees.lock().landing_waiters.len(), 0);
    // The same landing can resume in the prepared tree, keeping work that a reset would remove.
    write(&tree.path, "in-progress", "second landing");
    assert_eq!(replay(second, &two).unwrap().tree, tree.tree);
    assert_eq!(
        fs::read_to_string(tree.path.join("in-progress")).unwrap(),
        "second landing"
    );
    assert!(
        f.trees
            .lease_landing_for(first, &one, &tip)
            .unwrap()
            .is_none()
    );

    f.trees.release_landing(&tree.tree, Some(&tip)).unwrap();
    let next = f
        .trees
        .lease_landing_for(first, &one, &tip)
        .unwrap()
        .unwrap();
    assert_eq!(next.tree, tree.tree);
    assert!(!next.path.join("in-progress").exists());
}

#[test]
fn a_stopped_dead_or_stale_replay_waiter_does_not_block_verification() {
    let f = Fixture::with_landing(0, 2, 2);
    let tip = f.tip();
    let _first = f.trees.lease_landing("tip round", &tip).unwrap().unwrap();
    let second = f.trees.lease_landing("other", &tip).unwrap().unwrap();

    // 1. Explicit cancellation clears the waiter immediately.
    assert!(
        f.trees
            .lease_landing_for_replay("local:T1:replay", None, &tip, &[])
            .unwrap()
            .is_none()
    );
    f.trees.release_landing(&second.tree, Some(&tip)).unwrap();
    assert!(f.trees.lease_landing("tip 2", &tip).unwrap().is_none());
    f.trees.cancel_landing_wait("local:T1:replay", None);
    let bg = f.trees.lease_landing("tip 2", &tip).unwrap().unwrap();

    // 2. A stopped handle is pruned on the next background lease.
    let stopped = Handle::new("L-20").unwrap();
    f.record_handle("L-20", "running");
    assert!(
        f.trees
            .lease_landing_for_replay("local:T2:replay", Some(&stopped), &tip, &[])
            .unwrap()
            .is_none()
    );
    f.trees.release_landing(&bg.tree, Some(&tip)).unwrap();
    assert!(f.trees.lease_landing("tip 3", &tip).unwrap().is_none());
    ignite_store::local::handle_stops::set(
        &f.trees.lock().db,
        &ignite_store::local::rows::HandleStop {
            handle: stopped.to_string(),
            asked: true,
            refused: None,
            at: f.clock.now().to_string(),
        },
    )
    .unwrap();
    let bg = f
        .trees
        .lease_landing("tip 3", &tip)
        .unwrap()
        .expect("stopped replay waiter is pruned");

    // 3. A dead/finished handle is pruned on the next background lease.
    let dead = Handle::new("L-21").unwrap();
    f.record_handle("L-21", "running");
    assert!(
        f.trees
            .lease_landing_for_replay("local:T3:replay", Some(&dead), &tip, &[])
            .unwrap()
            .is_none()
    );
    f.trees.release_landing(&bg.tree, Some(&tip)).unwrap();
    assert!(f.trees.lease_landing("tip 4", &tip).unwrap().is_none());
    f.record_handle("L-21", "incomplete");
    let bg = f
        .trees
        .lease_landing("tip 4", &tip)
        .unwrap()
        .expect("dead replay waiter is pruned");

    // 4. A waiter that stops polling past the TTL is pruned using fake time.
    assert!(
        f.trees
            .lease_landing_for_replay("local:T4:replay", None, &tip, &[])
            .unwrap()
            .is_none()
    );
    f.trees.release_landing(&bg.tree, Some(&tip)).unwrap();
    assert!(f.trees.lease_landing("tip 5", &tip).unwrap().is_none());
    f.clock
        .advance(crate::trees::landing_waiters::LANDING_WAITER_TTL_S + 1.0);
    assert!(
        f.trees.lease_landing("tip 5", &tip).unwrap().is_some(),
        "stale replay waiter expires on fake clock"
    );
}

#[test]
fn landing_holders_reports_busy_trees_and_owners() {
    let f = Fixture::with_landing(0, 2, 2);
    let tip = f.tip();
    let owner = Handle::new("T-1").unwrap();
    f.record_handle("T-1", "running");
    let _first = f
        .trees
        .lease_landing_for("tip round", &owner, &tip)
        .unwrap()
        .unwrap();
    let _second = f
        .trees
        .lease_landing("someone-else", &tip)
        .unwrap()
        .unwrap();

    let holders = f.trees.landing_holders().unwrap();
    assert_eq!(
        holders,
        vec![
            "landing-1: tip round (T-1)".to_owned(),
            "landing-2: someone-else".to_owned(),
        ]
    );
}

/// A landing by verdict that gave its tree to another landing gets it back when it is free,
/// although another free tree was built nearer the tip.
#[test]
fn a_replay_gets_the_tree_it_had_before_one_built_nearer_the_tip() {
    let f = Fixture::with_landing(0, 2, 2);
    let (old, tip) = (f.commits[0].clone(), f.tip());
    let replay = Handle::new("L-30").unwrap();
    f.record_handle("L-30", "running");
    let holder = "local:T1:replay";
    let lease = |holder: &str| {
        let leased = f
            .trees
            .lease_landing_for_replay(holder, Some(&replay), &tip, &[]);
        leased.unwrap().expect("a free tree").tree
    };
    let had = lease(holder);
    let other = lease("local:T1:other");
    f.trees.release_landing(&had, Some(&old)).unwrap();
    f.trees.release_landing(&other, Some(&tip)).unwrap();

    assert_eq!(lease(holder), had);

    // A verb that has ended had no tree.
    f.trees.release_landing(&had, Some(&old)).unwrap();
    f.trees.clear_landing_waiters_for_owner(&replay);
    assert_eq!(lease(holder), other);
}

/// The join of a train waits for a tree beside a replay. Each waits for a tree of its own, so
/// holders go on giving trees up until both have one.
#[test]
fn a_waiting_join_gets_a_released_tree_beside_a_waiting_replay() {
    let f = Fixture::with_landing(0, 2, 2);
    let tip = f.tip();
    let first = f.trees.lease_landing("land 1", &tip).unwrap().unwrap();
    let second = f.trees.lease_landing("land 2", &tip).unwrap().unwrap();
    for handle in ["L-40", "T-40"] {
        f.record_handle(handle, "running");
    }
    let ask = |holder: &str, owner: &str| {
        let owner = Handle::new(owner).unwrap();
        f.trees
            .lease_landing_for_replay(holder, Some(&owner), &tip, &[])
            .unwrap()
            .map(|lease| lease.tree)
    };
    assert_eq!(ask("local:T1:replay", "L-40"), None);
    assert_eq!(ask("tip join", "T-40"), None);

    f.trees.release_landing(&first.tree, Some(&tip)).unwrap();
    assert!(f.trees.replay_waits(), "one tree is too few for both");
    assert_eq!(ask("tip join", "T-40"), Some(first.tree));
    assert!(f.trees.replay_waits());
    f.trees.release_landing(&second.tree, Some(&tip)).unwrap();
    assert!(!f.trees.replay_waits());
    assert_eq!(ask("local:T1:replay", "L-40"), Some(second.tree));
}

/// A round's later checks still need what its first ones built. On December 24, 2026 a cleanup
/// in the middle of a train's round deleted a test build that the round then made again.
#[test]
fn a_landing_tree_over_its_ceiling_keeps_the_builds_of_the_commit_it_holds() {
    // The commit a build was made at, the bytes in the tree, and whether the build is kept.
    for (landing, current, bytes, kept) in [
        (true, true, 140, true),
        // Past one and a half times the ceiling, even a build in use goes.
        (true, true, 160, false),
        // A build of an earlier commit is not in use.
        (true, false, 140, false),
        (false, true, 140, false),
    ] {
        let f = Fixture::new(1, 2);
        let (tree, path) = if landing {
            let lease = f.trees.lease_landing("tip verification", &f.tip());
            let lease = lease.unwrap().unwrap();
            (lease.tree, lease.path)
        } else {
            let lease = f.lease("T.1", false);
            (lease.tree, lease.path)
        };
        let profile = path.join("out/debug");
        write(&profile, ".fingerprint/pkg-aaaa/lib-pkg", "1234567890");
        write(&profile, "deps/libpkg-aaaa.rlib", &"x".repeat(bytes - 10));
        let cache = "incremental/pkg-aaaa/s-session/query-cache.bin";
        write(&profile, cache, &"x".repeat(50));
        let at = if current {
            f.tip()
        } else {
            f.commits[0].clone()
        };
        hold_build_in(&f, tree.as_str(), "tests", "2026-12-24T11:20:00.000Z", &at);
        let clean = |has_headroom| {
            let size = disk::Size::Logical;
            f.trees
                .prepare_build_with_headroom(&tree, 100, has_headroom, size, &|| false)
                .unwrap();
        };
        clean(true);
        let case = (landing, current, bytes);
        assert!(!profile.join(cache).exists(), "{case:?}");
        assert_eq!(profile.join("deps").exists(), kept, "{case:?}");
        // A volume without room for another build takes the outputs back all the same.
        clean(false);
        assert!(!profile.exists(), "{case:?}");
    }
}

#[test]
fn a_withdrawn_comparison_wait_leaves_the_next_released_tree_available() {
    let f = Fixture::with_landing(0, 2, 2);
    let tip = f.tip();
    let first = f.trees.lease_landing("land 1", &tip).unwrap().unwrap();
    let second = f.trees.lease_landing("land 2", &tip).unwrap().unwrap();
    let one = Handle::new("L-50").unwrap();
    let two = Handle::new("L-51").unwrap();
    f.record_handle("L-50", "running");
    f.record_handle("L-51", "running");

    assert!(
        f.trees
            .lease_landing_for_replay("local:T1:base", Some(&one), &tip, &[])
            .unwrap()
            .is_none()
    );
    assert!(
        f.trees
            .lease_landing_for_replay("local:T2:base", Some(&two), &tip, &[])
            .unwrap()
            .is_none()
    );
    assert_eq!(f.trees.lock().landing_waiters.len(), 2);

    // Withdrawing the first comparison leaves only the second waiter queued.
    f.trees.cancel_landing_wait("local:T1:base", Some(&one));
    assert_eq!(f.trees.lock().landing_waiters.len(), 1);

    // Releasing one tree covers the remaining waiter, so background callers yield until it too
    // withdraws.
    f.trees.release_landing(&second.tree, Some(&tip)).unwrap();
    assert!(f.trees.lease_landing("tip round", &tip).unwrap().is_none());

    f.trees.cancel_landing_wait("local:T2:base", Some(&two));
    assert!(!f.trees.replay_waits());
    let next = f
        .trees
        .lease_landing("tip round", &tip)
        .unwrap()
        .expect("withdrawn waits leave the released tree available");
    assert_eq!(next.tree, second.tree);
    drop(first);
}
