//! A pass of the recheck that ends early keeps the checks left to the replay that had passed.

use ignite_core::protocol::client::Exit;

use super::super::world_with_checks;
use super::turn::LONG_S;
use super::{World, in_verdict_mode};
use crate::land::tests::watch::in_activity;
use crate::steps;

/// A world whose gate left `unit:a` and `unit:b` to the replay, with `lint:size`, which passed
/// there. `unit:a` passes on the first replay, and `unit:b` stops before it finishes. `ra.txt`
/// and `rb.txt`, which only one of them reads, hold "new" once `staging` moves.
fn two_left_one_stopped() -> World {
    let world = in_verdict_mode(world_with_checks(vec![
        ("unit:a", vec!["x.txt", "ra.txt"]),
        ("unit:b", vec!["x.txt", "rb.txt"]),
        ("lint:size", vec!["d.txt", "r.txt"]),
    ]));
    world.gate.incomplete_by.lock().unwrap().extend([
        ("unit:a", "x.txt", "no-calibration"),
        ("unit:b", "x.txt", "no-calibration"),
        ("unit:b", "rb.txt", "stopped"),
    ]);
    world
        .git
        .land_other(&[("x.txt", "no-calibration"), ("d.txt", "old")]);
    world.hold("tree-01", "t.1", "local_a", &[("d.txt", "mine")]);
    world
}

/// The checks each replay had to run, in order.
fn replayed(world: &World) -> Vec<Vec<String>> {
    let replays = world.gate.replayed_checks.lock().unwrap();
    let names = |checks: &Vec<_>| checks.iter().map(ToString::to_string).collect();
    replays.iter().map(names).collect()
}

/// `staging` changes what every check reads while the checks left to the replay run. A pass of
/// those counts on any tip, so they are not ended, although the landing also owes a check of a
/// build family. That one reads what both sides changed, and runs on the newest tip. The next
/// replay then runs none of the others again.
#[test]
fn a_moved_tip_ends_no_check_left_to_the_replay_and_the_next_replay_runs_only_the_rest() {
    let world = two_left_one_stopped();
    world.gate.replayed.lock().unwrap().push("lint");
    world
        .git
        .land_other(&[("x.txt", "fixed"), ("rb.txt", "good")]);
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let moved = std::sync::atomic::AtomicBool::new(false);
    world.gate.during_recheck(move || {
        if moved.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        assert!(hub.other_takes("staging", || {
            git.land_other(&[("ra.txt", "new"), ("rb.txt", "new"), ("r.txt", "new")]);
        }));
        clock.advance(LONG_S);
        let activity = steps::current().expect("the landing's activity");
        // A watcher that is wrong stops the recheck within this time.
        assert!(!activity.wait_stop_requested(std::time::Duration::from_millis(500)));
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        replayed(&world),
        [vec!["unit:a", "unit:b"], vec!["lint:size"]],
        "{}",
        reply.text
    );
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
}

/// A tip that conflicts with the change ends the recheck, and the next one no longer conflicts.
/// The check that had passed by then does not run again, although its input changed too. The one
/// that was stopped does, and so does the build family that every replay judges.
#[test]
fn a_check_that_passed_before_a_conflict_ended_the_recheck_does_not_run_again() {
    let world = two_left_one_stopped();
    world.gate.replayed.lock().unwrap().push("lint");
    world
        .git
        .land_other(&[("x.txt", "fixed"), ("rb.txt", "stopped")]);
    let git = world.git.clone();
    let ended = std::sync::atomic::AtomicBool::new(false);
    world.gate.after_recheck(move || {
        if ended.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let conflict = (
            "/ignite-test-trees/tree-01".into(),
            vec!["c.txt".to_owned()],
        );
        git.repo.lock().unwrap().conflicts.extend([conflict]);
        git.land_other(&[("c.txt", "theirs")]);
        let activity = steps::current().expect("the landing's activity");
        // Only a hang ends this wait without a stop.
        assert!(activity.wait_stop_requested(std::time::Duration::from_secs(120)));
        git.land_other(&[
            ("c.txt", "reverted"),
            ("ra.txt", "new"),
            ("rb.txt", "new"),
            ("r.txt", "new"),
        ]);
        git.repo.lock().unwrap().conflicts.clear();
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        replayed(&world),
        [vec!["unit:a", "unit:b"], vec!["unit:b"], vec!["lint:size"]],
        "{}",
        reply.text
    );
}

/// The overlap check passes in the first part of a recheck, and the second part ends because
/// `staging` moved while a check could not finish. The check left to the replay that passed there
/// does not run again, and the overlap check does.
#[test]
fn a_pass_lost_in_its_second_part_keeps_only_the_checks_left_to_the_replay() {
    let mut world = two_left_one_stopped();
    world.ctx.config.land.recheck_on_overlap = vec!["lint:size".parse().unwrap()];
    world.git.land_other(&[
        ("x.txt", "fixed"),
        ("rb.txt", "stopped"),
        ("d.txt", "theirs"),
    ]);
    let merged =
        std::iter::repeat_with(|| super::super::repo::edits(&[("d.txt", "both")])).take(20);
    world.git.repo.lock().unwrap().replay_merges.extend(merged);
    let git = world.git.clone();
    let runs = std::sync::atomic::AtomicU32::new(0);
    world.gate.during_recheck(move || {
        // The second run is that of the checks left to the replay.
        if runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 1 {
            git.land_other(&[("ra.txt", "new"), ("rb.txt", "new"), ("r.txt", "new")]);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        replayed(&world),
        [
            vec!["lint:size"],
            vec!["unit:a", "unit:b"],
            vec!["lint:size"],
            vec!["unit:b"]
        ],
    );
}

/// Both checks left to the replay fail there and on `staging`, so the next pass runs them on
/// `staging` first. One is fixed there by then, and its turn ends before the other finishes. Its
/// pass says nothing of the change, so it still runs on the replay.
#[test]
fn a_check_that_passed_only_on_staging_still_runs_on_the_replay() {
    let world = two_left_one_stopped();
    let broken = [("unit:a", "ra.txt", "bad"), ("unit:b", "rb.txt", "bad")];
    world.gate.broken_by.lock().unwrap().extend(broken);
    world
        .git
        .land_other(&[("x.txt", "fixed"), ("ra.txt", "bad"), ("rb.txt", "bad")]);
    let (git, clock) = (world.git.clone(), world.clock.clone());
    let runs = std::sync::atomic::AtomicU32::new(0);
    world.gate.after_recheck(move || {
        match runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
            // The replay of pass 1. `staging` moves, so its failures cannot be filed, and
            // fixes `unit:a`.
            0 => {
                git.land_other(&[("ra.txt", "good")]);
            }
            // The run on `staging` of pass 2.
            1 => {
                git.land_other(&[("rb.txt", "good")]);
                clock.advance(LONG_S);
                let activity = steps::current().expect("the landing's activity");
                // Only a hang ends this wait without a stop.
                assert!(activity.wait_stop_requested(std::time::Duration::from_secs(120)));
            }
            _ => {}
        }
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(replayed(&world).last().unwrap()[0], "unit:a");
}
