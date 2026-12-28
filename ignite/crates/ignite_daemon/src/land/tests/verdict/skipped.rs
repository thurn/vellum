//! Rechecks that begin none of their checks, because `staging` changed what they read while they
//! were listed, and those of a ticket's held checks that end for the same reason (see
//! `land::stale`).

use ignite_core::protocol::client::Exit;

use super::World;
use super::builds::staging_moves;
use super::switched_off::moved_during_the_gate;
use super::turn::{LONG_S, gated, other_lands};
use crate::land::tests::watch::in_activity;

/// Each of the next rechecks takes as long as `listings` says to list its checks, and another
/// machine lands `b.txt`, which they read, just before the first of them would begin.
fn advance_during_listings(world: &World, listings: &[f64]) {
    let mut hooks = world.gate.on_replay_listing.lock().unwrap();
    for (n, seconds) in (1..).zip(listings.iter().copied()) {
        let (clock, git, hub) = (world.clock.clone(), world.git.clone(), world.hub.clone());
        hooks.push_back(Box::new(move || {
            clock.advance(seconds);
            assert!(other_lands(&hub, &git, n));
        }));
    }
}

/// The checks begin once, on the newest tip, whether the time so far was too short for the watcher
/// to end the recheck or an earlier one had already been ended.
#[test]
fn checks_whose_inputs_changed_during_two_listings_begin_only_on_the_final_base() {
    for listings in [[60.0, 60.0], [496.0, 60.0], [60.0, 496.0]] {
        let world = gated();
        advance_during_listings(&world, &listings);

        let reply = world.land_as("tree-01", "local_a");

        let case = format!("{listings:?}: {}", reply.text);
        assert_eq!(reply.exit, Exit::Success, "{case}");
        assert!(reply.text.contains("in pass 3 ("), "{case}");
        let runs = world.gate.checks_runs.lock().unwrap();
        assert_eq!(runs.len(), 1, "{case}");
        assert_eq!(runs[0].1, ["unit:both"], "{case}");
        let pushes = world.git.pushes();
        assert_eq!(pushes.len(), 1, "{case}");
        let checked = world.git.repo.lock().unwrap().checked_out[&runs[0].0].clone();
        assert_eq!(checked, pushes[0].1, "{case}");
        let history = world.git.repo.lock().unwrap().history.clone();
        let below = history.iter().rev().nth(1).cloned();
        assert_eq!(world.git.parent_of(&checked), below, "{case}");
    }
}

#[test]
fn a_break_that_the_final_base_brings_is_found_after_two_skipped_rechecks() {
    let world = gated();
    advance_during_listings(&world, &[60.0, 60.0]);
    let breaks = vec![("a.txt", "mine"), ("b.txt", "other 2")];
    let mut unbuildable = world.gate.unbuildable_with.lock().unwrap();
    unbuildable.push(("unit:both", breaks));
    drop(unbuildable);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("passes on staging"), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
}

/// `staging` moves during every listing, and the first one shows that the recheck is too long for a
/// turn. The third recheck runs its checks all the same, so that they cannot be put off for ever.
#[test]
fn a_third_recheck_in_a_row_begins_its_checks_although_the_tip_moved() {
    let world = gated();
    advance_during_listings(&world, &[496.0, 60.0, 60.0]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 4 ("), "{}", reply.text);
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 2);
    assert_eq!(world.hub.holder("staging"), None);
}

/// Without a known long recheck, the two lost passes bring the landing to its turn as others do.
#[test]
fn a_landing_whose_checks_never_began_in_two_passes_takes_its_turn() {
    let world = gated();
    advance_during_listings(&world, &[60.0, 60.0]);
    let (hub, git) = (world.hub.clone(), world.git.clone());
    world
        .gate
        .during_recheck(move || assert!(!other_lands(&hub, &git, 3)));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.hub.turns_taken(), 1);
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 1);
}

/// The checks that ran in the gate and then in each run of the ticket's held checks.
fn held_runs(world: &World) -> Vec<Vec<String>> {
    let passes = world.gate.passes.lock().unwrap();
    assert!(!passes.is_empty());
    passes[1..].to_vec()
}

/// A ticket's switched-off check runs before the rest of the recheck. It used to begin on the old
/// tip even when `staging` had changed what it reads while it was listed.
#[test]
fn a_held_check_whose_inputs_changed_while_it_was_listed_begins_only_on_the_final_base() {
    let world = moved_during_the_gate("b.txt", "theirs");
    advance_during_listings(&world, &[60.0]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    assert_eq!(held_runs(&world), [["unit:both"]]);
    assert_eq!(world.landings()[0].work.replay_passes.len(), 1);
}

/// A held check can run or compile for far longer than a turn. It used to run to its end although
/// `staging` had moved to a commit that changed what it reads, because the thread that compares
/// the two was never told what it reads.
#[test]
fn a_long_run_of_a_held_check_ends_when_staging_changes_what_it_reads() {
    let world = moved_during_the_gate("b.txt", "theirs");
    staging_moves(&world, "b.txt", LONG_S, &[true]);

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!activity.stop_requested());
    assert!(
        reply.text.contains("so it was ended after 241 s"),
        "{}",
        reply.text
    );
    assert_eq!(held_runs(&world), [vec![], vec!["unit:both".to_owned()]]);
    assert_eq!(world.git.pushes().len(), 1);
}

/// A commit that touches nothing the held check reads leaves its result to answer the next pass,
/// which does not list the check's family again.
#[test]
fn a_long_run_of_a_held_check_goes_on_when_staging_changes_another_file() {
    let world = moved_during_the_gate("b.txt", "theirs");
    staging_moves(&world, "z.txt", LONG_S, &[false]);

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(held_runs(&world), [["unit:both".to_owned()]]);
}
