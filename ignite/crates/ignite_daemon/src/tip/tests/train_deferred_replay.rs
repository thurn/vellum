//! A sweep of deferred checks gives its landing tree to a landing's waiting replay before its
//! next batch, and a train's round does not.

use std::sync::atomic::Ordering;

use super::deferred::{promoting, promoting_with, ran_at, round, ship};
use super::*;

#[test]
fn a_sweep_ends_before_its_next_batch_when_a_replay_waits_for_a_landing_tree() {
    let (fleet, expensive, old) = promoting();
    let mut verifier = fleet.local();
    ship(&fleet, &mut verifier);
    let work = &fleet.world.work;
    work.replay_waits.store(true, Ordering::SeqCst);

    // Two families, one batch each. The first runs even though a replay waits already, so that
    // a stream of landings cannot stop every sweep before it has run anything.
    for check in [&old, &expensive] {
        let before = work.runs().len();
        assert_eq!(
            round(&fleet, &mut verifier),
            TipOutcome::Swept {
                ran: 1,
                failed: vec![]
            }
        );
        assert_eq!(
            ran_at(&fleet, CUT, before),
            std::slice::from_ref(&check.check)
        );
    }
    assert!(verifier.next_candidate(&fleet.linux).unwrap().is_none());
}

/// `promoting_with` asserts that the train's own round ran every check it requires and passed.
#[test]
fn a_trains_round_keeps_its_landing_tree_while_a_replay_waits() {
    promoting_with(|fleet| {
        fleet.world.work.replay_waits.store(true, Ordering::SeqCst);
    });
}
