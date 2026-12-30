//! A landing by verdict whose gate fails on a check that fails at its older base too keeps its
//! base and everything built there, and runs only that check on the replayed commit.

use ignite_core::protocol::client::Exit;

use super::super::world_with_checks;
use super::rebased::judged;
use super::recheck::{free_landing_tree, landing_tree_busy_for};
use super::turn::{LONG_S, other_lands};
use super::{World, base_of, broken_b, in_verdict_mode};
use crate::land::env::LandTrees as _;
use crate::land::tests::watch::in_activity;
use crate::steps;

/// The check is fixed at the tip, so it passes on the replay. Nothing is filed against the old
/// base, and the rest of the gate is not run at another commit.
#[test]
fn a_check_fixed_since_the_base_runs_on_the_replay_and_the_gate_is_kept() {
    let world = broken_b();
    world.git.land_other(&[("b.txt", "broken")]);
    let base = world.git.tip_now();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), base);
    let runs = world.gate.checks_runs.lock().unwrap().clone();
    let ran: Vec<_> = runs.iter().map(|(_, ran)| ran.clone()).collect();
    assert_eq!(
        ran,
        vec![vec!["unit:both".to_owned()]; 2],
        "base, then replay"
    );
    assert!(world.hub.hub.regressions().is_empty());
    assert_eq!(world.git.pushes().len(), 1);
    // The hub gets no verdict: a daemon that reused it might not run the check on its replay.
    assert!(
        reply.text.contains("this machine: 1 of its checks"),
        "{}",
        reply.text
    );
    assert!(world.hub.hub.stored_verdicts().is_empty());
}

/// The check still fails at the tip, so the replay files it as a regression there and the
/// landing goes on, as a landing on the tip does.
#[test]
fn a_check_that_still_fails_at_the_tip_is_filed_there_and_left_out() {
    let world = broken_b();
    world.git.land_other(&[("b.txt", "broken")]);
    let base = world.git.tip_now();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("c.txt", "later")]);
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), base);
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    assert_eq!(regressions[0].first_bad, tip);
    assert_eq!(world.git.pushes().len(), 1);
}

/// The base's fault hid that the change breaks the check as well. With the fault fixed at the
/// tip, the replay shows it, and nothing is pushed.
#[test]
fn a_change_that_breaks_the_check_too_is_refused_at_the_replay() {
    let world = broken_b();
    let mut broken_by = world.gate.broken_by.lock().unwrap();
    broken_by.push(("unit:both", "a.txt", "bad"));
    drop(broken_by);
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "bad")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("unit:both: passes on staging"),
        "{}",
        reply.text
    );
    assert!(world.git.pushes().is_empty());
    assert!(world.hub.hub.regressions().is_empty());
}

/// A change that edits the failing check's own file is judged the same way: the gate keeps its
/// base and what it passed, and the edited check runs on the replay, whether or not another
/// ticket already holds its regression.
#[test]
fn a_failing_check_that_the_change_edits_runs_on_the_replay_and_the_gate_is_kept() {
    let world = broken_b();
    world.gate.edited.lock().unwrap().push("unit:both");
    world.git.land_other(&[("b.txt", "broken")]);
    let base = world.git.tip_now();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), base, "the ticket tree was not rebased");
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes.len(), 2, "{passes:?}");
    assert!(
        passes[1].is_empty(),
        "the second gate takes every other check from the cache: {passes:?}"
    );
    let runs = world.gate.checks_runs.lock().unwrap().clone();
    let ran: Vec<_> = runs.iter().map(|(_, ran)| ran.clone()).collect();
    assert_eq!(
        ran,
        vec![vec!["unit:both".to_owned()]; 2],
        "base, then replay"
    );
    assert_eq!(world.git.pushes().len(), 1);
}

/// The edit itself breaks the check, which the base's fault hid. The replay runs the edited
/// check, finds that it passes at the tip without the change, and refuses the landing.
#[test]
fn an_edited_check_that_fails_only_with_the_change_is_refused_at_the_replay() {
    let world = broken_b();
    world.gate.edited.lock().unwrap().push("unit:both");
    let broken = ("unit:both", "a.txt", "bad");
    world.gate.broken_by.lock().unwrap().push(broken);
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "bad")]);
    world.git.land_other(&[("b.txt", "fixed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("unit:both: passes on staging"),
        "{}",
        reply.text
    );
    assert!(world.git.pushes().is_empty());
}

/// The gate leaves `unit:both` to the replay and then ends with an incomplete family, so the
/// landing rebases onto the tip and never replays that gate. The gate at the tip judges
/// `unit:both` again instead of carrying its family over as passed.
#[test]
fn a_check_left_to_a_replay_that_never_runs_is_judged_by_the_gate_on_the_tip() {
    let world = in_verdict_mode(world_with_checks(vec![
        ("unit:both", vec!["a.txt", "b.txt"]),
        ("other:ok", vec!["d.txt"]),
    ]));
    let broken = ("unit:both", "b.txt", "broken");
    world.gate.broken_by.lock().unwrap().push(broken);
    world
        .git
        .land_other(&[("b.txt", "broken"), ("d.txt", "unready")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("d.txt", "ready")]);
    let tip = world.git.tip_now();
    // The `other` family lists in the first gate, and not from the second one on.
    let gate = world.gate.clone();
    let mut hooks = world.gate.hooks.lock().unwrap();
    hooks.push_back(Box::new(|| {}));
    hooks.push_back(Box::new(move || {
        let incomplete = ("other", "d.txt", "unready");
        gate.incomplete_family_by.lock().unwrap().push(incomplete);
    }));
    drop(hooks);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), tip);
    let regressions = world.hub.hub.regressions();
    assert_eq!(regressions.len(), 1, "{regressions:?}");
    assert_eq!(regressions[0].check.as_str(), "unit:both");
}

/// A failed build sends the gate to the tip. The finished lint still reads the same files,
/// while formatting reads a landed edit and a family that could not list has no result.
#[test]
fn a_build_retry_judges_only_families_without_an_unchanged_pass() {
    let world = in_verdict_mode(world_with_checks(vec![
        ("lint:style", vec!["a.txt"]),
        ("format:workspace", vec!["a.txt", "c.txt"]),
        ("build:unit", vec!["a.txt", "b.txt"]),
        ("other:unlisted", vec!["d.txt"]),
    ]));
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("build:unit", vec![("b.txt", "broken")]));
    world
        .gate
        .incomplete_family_by
        .lock()
        .unwrap()
        .push(("other", "d.txt", "unready"));
    world
        .git
        .land_other(&[("b.txt", "broken"), ("d.txt", "unready")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world
        .git
        .land_other(&[("b.txt", "fixed"), ("c.txt", "new"), ("d.txt", "ready")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        judged(&world),
        vec![
            vec!["lint", "format", "build", "other"],
            vec!["format", "build", "other"]
        ]
    );
    assert_eq!(world.git.pushes().len(), 1);
}

/// When a build fails at the tip, the worker can fix it without moving the base.
#[test]
fn a_repaired_build_reuses_the_unchanged_family_at_the_same_base() {
    let world = in_verdict_mode(world_with_checks(vec![
        ("lint:style", vec!["a.txt"]),
        ("build:unit", vec!["b.txt"]),
    ]));
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("build:unit", vec![("b.txt", "broken")]));
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("a.txt", "mine"), ("b.txt", "broken")],
    );
    let refused = world.land_as("tree-01", "local_a");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);

    world.git.commit_on(
        std::path::Path::new("/ignite-test-trees/tree-01"),
        &[("b.txt", "fixed")],
    );
    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(judged(&world), vec![vec!["lint", "build"], vec!["build"]]);
    assert_eq!(world.git.pushes().len(), 1);
}

/// A gate left a check to the replay, which then found no landing tree. The next landing of the
/// same change runs no gate, so it lists and builds nothing for the families that passed, and
/// runs only that check, on its replay.
#[test]
fn a_gate_that_left_a_check_to_the_replay_is_not_run_again_for_the_same_change() {
    let (world, gates) = left_a_check_and_found_no_tree();

    let retried = world.land_as("tree-01", "local_a");

    assert_eq!(retried.exit, Exit::Success, "{}", retried.text);
    assert_eq!(judged(&world), gates, "{}", retried.text);
    let runs = world.gate.checks_runs.lock().unwrap();
    assert_eq!(runs.last().unwrap().1, ["unit:both"], "{runs:?}");
}

/// The next landing still judges the check that the first gate left: when the replay shows that
/// the change breaks it, nothing is pushed.
#[test]
fn a_reused_gate_does_not_hide_the_check_it_left_to_the_replay() {
    let (world, gates) = left_a_check_and_found_no_tree();
    let broken = ("unit:both", "a.txt", "mine");
    world.gate.broken_by.lock().unwrap().push(broken);

    let retried = world.land_as("tree-01", "local_a");

    assert_eq!(retried.exit, Exit::CheckFailed, "{}", retried.text);
    assert!(
        retried.text.contains("unit:both: passes on staging"),
        "{}",
        retried.text
    );
    assert_eq!(judged(&world), gates);
    assert!(world.git.pushes().is_empty());
}

/// A landing whose gate left `unit:both` to the replay and passed the rest, and whose replay
/// was then refused because no landing tree was free. One is free again when this returns, with
/// the families each gate judged.
fn left_a_check_and_found_no_tree() -> (World, Vec<Vec<String>>) {
    let mut world = in_verdict_mode(world_with_checks(vec![
        ("unit:both", vec!["a.txt", "b.txt"]),
        ("other:ok", vec!["a.txt"]),
    ]));
    let broken = ("unit:both", "b.txt", "broken");
    world.gate.broken_by.lock().unwrap().push(broken);
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "fixed")]);
    // The comparison at the base, after the first gate, finds the landing tree free. Another
    // holder takes the tree during the second gate, before the replay asks for it.
    landing_tree_busy_for(&mut world, None);
    free_landing_tree(&world);
    let trees = world.trees.clone();
    let tip = world.git.tip_now();
    let mut hooks = world.gate.hooks.lock().unwrap();
    hooks.push_back(Box::new(|| {}));
    hooks.push_back(Box::new(move || {
        trees.lease_landing("someone-else", &tip).unwrap().unwrap();
    }));
    drop(hooks);

    let refused = world.land_as("tree-01", "local_a");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        refused.text.contains("no landing tree is free"),
        "{}",
        refused.text
    );
    free_landing_tree(&world);
    let gates = judged(&world);
    (world, gates)
}

/// A world whose `unit:both` cannot run on the landing's base, where `b.txt` holds
/// "no-calibration", with `later` landed since.
pub(super) fn incomplete_at_base(later: &[(&str, &str)]) -> World {
    let world = in_verdict_mode(world_with_checks(vec![
        ("unit:both", vec!["a.txt", "b.txt"]),
        ("other:ok", vec!["d.txt"]),
    ]));
    let incomplete = ("unit:both", "b.txt", "no-calibration");
    world.gate.incomplete_by.lock().unwrap().push(incomplete);
    world.git.land_other(&[("b.txt", "no-calibration")]);
    let mine = [("a.txt", "mine"), ("d.txt", "mine")];
    world.hold("tree-01", "t.1", "local_a", &mine);
    world.git.land_other(later);
    world
}

/// The commits landed since the base let the check run. The landing keeps its base and what its
/// gate passed, and runs only that check, on the replayed commit.
#[test]
fn a_check_incomplete_at_the_base_runs_on_the_replay_and_the_gate_is_kept() {
    let world = incomplete_at_base(&[("b.txt", "fixed")]);
    let base = base_of(&world);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(base_of(&world), base, "the ticket tree was not rebased");
    let passes = world.gate.passes.lock().unwrap().clone();
    assert_eq!(passes.len(), 2, "{passes:?}");
    assert!(passes[1].is_empty(), "nothing ran twice: {passes:?}");
    let runs = world.gate.checks_runs.lock().unwrap().clone();
    let ran: Vec<_> = runs.iter().map(|(_, ran)| ran.clone()).collect();
    assert_eq!(ran, vec![vec!["unit:both".to_owned()]], "only the replay");
    assert_eq!(world.git.pushes().len(), 1);
    assert!(world.hub.hub.regressions().is_empty());
    assert!(world.hub.hub.stored_verdicts().is_empty());
}

/// Once a check left to the replay passes on a replay, losing the tip before push does not run
/// that check again on the next pass.
#[test]
fn a_check_left_to_the_replay_is_not_run_again_after_passing_on_a_replay() {
    let world = incomplete_at_base(&[("b.txt", "fixed")]);
    // Advance staging once during pass 1's replay, so pass 1 loses the tip and pass 2 starts.
    let git = world.git.clone();
    let moved = std::sync::atomic::AtomicBool::new(false);
    world.gate.during_recheck(move || {
        if !moved.swap(true, std::sync::atomic::Ordering::SeqCst) {
            git.land_other(&[("c.txt", "moved-tip")]);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let runs = world.gate.checks_runs.lock().unwrap().clone();
    let ran: Vec<_> = runs.iter().map(|(_, ran)| ran.clone()).collect();
    assert_eq!(
        ran,
        vec![vec!["unit:both".to_owned()]],
        "unit:both passed on pass 1's replay and must not run again on pass 2: {ran:?}"
    );
    assert_eq!(world.git.pushes().len(), 1);
}

/// The checks each recheck ran.
fn rechecks(world: &World) -> Vec<Vec<String>> {
    let runs = world.gate.checks_runs.lock().unwrap();
    runs.iter().map(|(_, ran)| ran.clone()).collect()
}

/// `staging` changes an input of the check in every recheck, and each takes longer than a turn.
/// A pass of the check on any replay counts, so the first recheck is not ended, and the second
/// pass runs nothing. It begins with the lease of the lost push, so it cannot lose the tip again.
#[test]
fn a_long_recheck_of_checks_left_to_the_replay_is_not_ended_for_a_moved_tip() {
    let world = incomplete_at_base(&[("b.txt", "fixed")]);
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let runs = std::sync::atomic::AtomicU32::new(0);
    world.gate.during_recheck(move || {
        let n = runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        assert!(other_lands(&hub, &git, n));
        clock.advance(LONG_S);
        let activity = steps::current().expect("the landing's activity");
        // A watcher that is wrong stops the recheck within this time.
        assert!(!activity.wait_stop_requested(std::time::Duration::from_millis(500)));
    });

    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(!activity.stop_requested());
    assert_eq!(rechecks(&world), [["unit:both"]], "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
    let last = world.hub.acquired.lock().unwrap().last().cloned().unwrap();
    assert_eq!((&last["turn"], &last["lost"]), (&true.into(), &1.into()));
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}

/// Listing such a check can build for minutes. The check then begins although `staging` has
/// changed what it reads, because the next pass would have to build again to get as far.
#[test]
fn a_check_left_to_the_replay_begins_although_staging_moved_during_its_listing() {
    let world = incomplete_at_base(&[("b.txt", "fixed")]);
    // Only the first of these happens, because the second pass has nothing to list.
    let mut hooks = world.gate.on_replay_listing.lock().unwrap();
    for n in [1, 2] {
        let (clock, git, hub) = (world.clock.clone(), world.git.clone(), world.hub.clone());
        hooks.push_back(Box::new(move || {
            clock.advance(60.0);
            assert!(other_lands(&hub, &git, n));
        }));
    }
    drop(hooks);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(rechecks(&world), [["unit:both"]], "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
}

/// Two passes are lost to an overlap check, so the third is the landing's turn. The check left to
/// the replay outlasts it. The lease is free again at the limit, and the check still finishes.
#[test]
fn a_check_left_to_the_replay_that_outlasts_a_turn_frees_the_lease_and_goes_on() {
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
    let mut repo = world.git.repo.lock().unwrap();
    repo.replay_merges.extend(merged);
    drop(repo);
    let mut hooks = world.gate.on_replay_listing.lock().unwrap();
    for n in ["1", "2"] {
        let (git, hub) = (world.git.clone(), world.hub.clone());
        hooks.push_back(Box::new(move || {
            assert!(hub.other_takes("staging", || {
                git.land_other(&[("c.txt", n)]);
            }));
        }));
    }
    drop(hooks);
    let (hub, git, clock) = (world.hub.clone(), world.git.clone(), world.clock.clone());
    let runs = std::sync::atomic::AtomicU32::new(0);
    world.gate.during_recheck(move || {
        // The overlap check runs first in the turn, and then the check left to the replay.
        if runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst) != 1 {
            return;
        }
        assert_eq!(hub.turns_taken(), 1);
        // The lease has also expired by then, so the hub may note its release as one of a holder
        // that has left.
        let freed = || {
            let own = |list: &[String]| list.iter().filter(|holder| *holder == "m-1:t.1").count();
            own(&hub.released.lock().unwrap()) + own(&hub.left.lock().unwrap())
        };
        let before = freed();
        clock.advance(LONG_S);
        while freed() == before {
            std::thread::yield_now();
        }
        let activity = steps::current().expect("the landing's activity");
        assert!(!activity.stop_requested());
        assert!(other_lands(&hub, &git, 3));
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let ran = rechecks(&world).concat();
    let left = ran.iter().filter(|check| *check == "unit:both").count();
    assert_eq!(left, 1, "{ran:?}: {}", reply.text);
    assert!(reply.text.contains("in pass 4 ("), "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(world.hub.holder("staging"), None);
}

/// The check cannot run on the replayed commit either, so nothing says that the change is right
/// and nothing is pushed.
#[test]
fn a_check_still_incomplete_on_the_replay_refuses_the_landing() {
    let world = incomplete_at_base(&[("c.txt", "unrelated")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("unit:both: the replay check did not complete"),
        "{}",
        reply.text
    );
    assert!(world.git.pushes().is_empty());
    assert!(world.hub.hub.regressions().is_empty());
}

/// A check left to the replay from an older base may have been deleted on `staging` since.
/// When the replay's family lists cleanly without it, it is cleared rather than refusing the
/// landing as incomplete.
#[test]
fn a_check_left_to_the_replay_that_no_longer_exists_is_cleared() {
    let world = incomplete_at_base(&[("b.txt", "deleted")]);
    world
        .gate
        .absent_by
        .lock()
        .unwrap()
        .push(("unit:both", "b.txt", "deleted"));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
    assert!(world.hub.hub.regressions().is_empty());
}

#[test]
fn a_check_that_counts_on_any_tip_survives_moves_during_checkout() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let world = incomplete_at_base(&[("b.txt", "fixed")]);
    let resets = Arc::new(AtomicUsize::new(0));
    let (seen, git) = (resets.clone(), world.git.clone());
    *world.trees.on_replay_checkout.lock().unwrap() = Some(Box::new(move |_| {
        let n = seen.fetch_add(1, Ordering::SeqCst);
        if n < 3 {
            git.land_other(&[("b.txt", &format!("fixed again {n}"))]);
        }
    }));

    // Deliver any moves still due before the push, even if only one checkout ran.
    let (seen, git) = (resets.clone(), world.git.clone());
    world.gate.during_recheck(move || {
        for n in seen.load(Ordering::SeqCst)..3 {
            git.land_other(&[("b.txt", &format!("fixed again {n}"))]);
        }
    });

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(resets.load(Ordering::SeqCst), 1, "{}", reply.text);
    assert_eq!(rechecks(&world), [["unit:both"]]);
    assert_eq!(world.git.pushes().len(), 1);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
}

/// The old base cannot build the library. The tip fixes it but the client cannot
/// list its checks there. The unit build has passed throughout.
pub(super) fn incomplete_after_build_failure() -> World {
    use std::sync::{Arc, Mutex};

    let mut world = in_verdict_mode(world_with_checks(vec![
        (
            "unit:both",
            vec!["a.txt", "b.txt", "generated.rs", "features.toml"],
        ),
        ("library:build", vec!["c.txt"]),
        ("client:scene", vec!["d.txt"]),
    ]));
    let db = ignite_store::local::open_in_memory().unwrap();
    Arc::get_mut(&mut world.landing).unwrap().emergency_db = Some(Arc::new(Mutex::new(db)));
    world.ctx.config.land.recheck_builds = true;
    world
        .gate
        .builds
        .lock()
        .unwrap()
        .extend(["unit", "library", "client"]);
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("library:build", vec![("c.txt", "broken")]));
    world
        .gate
        .incomplete_family_by
        .lock()
        .unwrap()
        .push(("client", "d.txt", "unready"));
    world.git.land_other(&[("c.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world
        .git
        .land_other(&[("c.txt", "fixed"), ("d.txt", "unready")]);

    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert_eq!(
        judged(&world),
        [vec!["unit", "library", "client"], vec!["library", "client"]]
    );
    assert!(world.git.pushes().is_empty());
    assert!(world.hub.hub.stored_verdicts().is_empty());
    world
}

#[test]
fn an_incomplete_listing_is_retried_alone_and_still_blocks_the_landing() {
    let world = incomplete_after_build_failure();

    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert_eq!(&judged(&world)[2..], &[vec!["client"]]);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn an_incomplete_listing_is_retried_directly_on_the_new_tip() {
    let world = incomplete_after_build_failure();
    world.git.land_other(&[("d.txt", "ready")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(&judged(&world)[2..], &[vec!["client"]]);
    assert_eq!(world.git.pushes().len(), 1);
}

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

/// `staging` changes what the recheck reads while it runs, which ends the pass. The check that
/// had passed by then does not run again, although its input changed too. The one that was
/// stopped does, and so does the build family that every replay judges.
#[test]
fn a_check_that_passed_before_a_moved_tip_ended_the_recheck_does_not_run_again() {
    let world = two_left_one_stopped();
    world.gate.replayed.lock().unwrap().push("lint");
    world
        .git
        .land_other(&[("x.txt", "fixed"), ("rb.txt", "stopped")]);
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
        // Only a hang ends this wait without a stop.
        assert!(activity.wait_stop_requested(std::time::Duration::from_secs(120)));
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("so it was ended"), "{}", reply.text);
    assert_eq!(
        replayed(&world),
        [
            vec!["unit:a", "unit:b", "lint:size"],
            vec!["unit:b", "lint:size"]
        ],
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
    world.gate.during_recheck(move || {
        match runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
            // The replay of pass 1, so its comparison cannot file the failures.
            0 => git.land_other(&[("c.txt", "moved")]),
            // The run on `staging` of pass 2.
            2 => {
                git.land_other(&[("ra.txt", "good"), ("rb.txt", "good")]);
                clock.advance(LONG_S);
                let activity = steps::current().expect("the landing's activity");
                // Only a hang ends this wait without a stop.
                assert!(activity.wait_stop_requested(std::time::Duration::from_secs(120)));
            }
            _ => {}
        }
    });

    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    println!("{}\n{:?}\n{:?}", reply.text, replayed(&world), rechecks(&world));
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(replayed(&world).last().unwrap()[0], "unit:a");
}
