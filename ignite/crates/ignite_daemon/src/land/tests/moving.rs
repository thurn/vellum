//! A pool worker's landing that the hub moves to a faster machine stops before it gates, and
//! one the hub keeps lands as before.

use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ignite_core::config::LandMode;
use ignite_core::protocol::client::{Exit, Reply};
use ignite_core::protocol::hub::landing_move::MoveTarget;

use super::fakes::TestGit;
use super::recheck::{refused_then_edited, world_with_db};
use super::watch::in_activity;
use super::{Landing, Records, World, world};

fn jarvis() -> MoveTarget {
    MoveTarget {
        machine: "jarvis".to_owned(),
        speed: "1.0".parse().unwrap(),
        here: "0.13".parse().unwrap(),
    }
}

#[test]
fn a_moved_landing_stops_before_its_gate_and_tells_the_worker_to_release() {
    let world = world();
    world.hold("tree-01", "t.1", "cli-claude-7", &[("a.txt", "mine")]);
    *world.hub.moves_to.lock().unwrap() = Some(jarvis());
    let reply = world.land_as("tree-01", "cli-claude-7");
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    assert!(reply.text.contains("t.1 lands there"), "{}", reply.text);
    assert!(reply.text.contains("ignite release -m"), "{}", reply.text);
    assert!(world.gate.passes.lock().unwrap().is_empty());
    assert!(world.landings().is_empty());
}

#[test]
fn a_session_outside_the_pool_lands_here_even_when_a_faster_machine_has_room() {
    let world = world();
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    *world.hub.moves_to.lock().unwrap() = Some(jarvis());
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.landings().len(), 1);
}

#[test]
fn an_exact_tip_retry_rechecks_only_tests_that_read_the_moved_dependency() {
    use super::races::{CORE, IGNITE_B, cloud_ignite_change_with};

    let world = cloud_ignite_change_with(vec![
        ("rel:library", vec![CORE]),
        ("rel:downstream", vec![CORE, IGNITE_B]),
    ]);
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(&[(IGNITE_B, "dependency")]));
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        *world.gate.passes.lock().unwrap(),
        [
            vec!["rel:library", "rel:downstream"],
            vec!["rel:downstream"]
        ]
    );
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    let history = world.git.repo.lock().unwrap().history.clone();
    assert_eq!(world.git.parent_of(&pushes[0].1), Some(history[1].clone()));
}

/// The first advance requires a build on the replay. The second lands as that build finishes
/// listing checks, before the next timer poll.
fn advance_before_checks(path: &'static str, seconds: f64) -> super::World {
    use super::verdict::{base_of, in_verdict_mode, store_verdict};
    let mut world = in_verdict_mode(super::world_with_checks(vec![
        ("unit:build", vec!["a.txt", "b.txt"]),
        ("unit:test", vec!["a.txt", "b.txt"]),
        ("unit:other", vec!["a.txt", "c.txt"]),
    ]));
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    store_verdict(&world, &base_of(&world));
    world.git.land_other(&[("b.txt", "first")]);
    let (clock, git, hub) = (world.clock.clone(), world.git.clone(), world.hub.clone());
    let mut listings = world.gate.on_replay_listing.lock().unwrap();
    listings.push_back(Box::new(move || {
        clock.advance(seconds);
        assert!(hub.other_takes("staging", || git.land_other(&[(path, "second")])));
    }));
    drop(listings);
    world
}

#[test]
fn a_long_listing_skips_obsolete_checks_and_lands_on_the_second_tip() {
    // Run without a timer so only the decision at dispatch can skip the obsolete checks.
    let world = advance_before_checks("b.txt", 496.0);
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let runs = world.gate.checks_runs.lock().unwrap();
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert_eq!(runs[0].1, ["unit:build", "unit:test"]);
    let pushed = world.git.pushes();
    assert_eq!(pushed.len(), 1);
    let history = world.git.repo.lock().unwrap().history.clone();
    assert_eq!(world.git.parent_of(&pushed[0].1), Some(history[2].clone()));
    assert_eq!(world.hub.turns_taken(), 0);
    assert!(reply.text.contains("ended after 496 s"), "{}", reply.text);
    assert!(reply.text.contains("in pass 2 ("), "{}", reply.text);
}

#[test]
fn the_restarted_recheck_refuses_a_break_introduced_by_the_second_tip() {
    let world = advance_before_checks("b.txt", 496.0);
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("unit:build", vec![("a.txt", "mine"), ("b.txt", "second")]));
    let (activity, reply) = super::watch::in_activity(|| world.land_as("tree-01", "local_a"));
    assert!(!activity.stop_requested());
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(world.git.pushes().is_empty());
    assert_eq!(world.hub.holder("staging"), None);
    assert!(reply.text.contains("passes on staging"), "{}", reply.text);
    assert!(reply.text.contains("ended after 496 s"), "{}", reply.text);
    let json = reply.json.unwrap();
    assert_eq!(json["failures"][0]["check"], "unit:build");
    assert_eq!(json["landing"]["passes"].as_array().unwrap().len(), 2);
}

#[test]
fn an_edit_outside_the_selected_inputs_keeps_the_checks_of_a_short_or_long_listing() {
    for seconds in [60.0, 496.0] {
        let world = advance_before_checks("c.txt", seconds);
        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let runs = world.gate.checks_runs.lock().unwrap();
        assert_eq!(runs.len(), 2, "{runs:?}");
        assert_eq!(runs[0].1, ["unit:build", "unit:test"]);
        assert_eq!(runs[1].1, ["unit:other"]);
    }
}

#[test]
fn an_independent_package_move_keeps_the_other_release_tests_on_the_exact_tip() {
    use super::races::{CORE, IGNITE_B, cloud_ignite_change_with, comments};

    let world = cloud_ignite_change_with(vec![
        ("rel:independent", vec![CORE]),
        ("rel:dependency", vec![IGNITE_B]),
        ("rel:consumer", vec![CORE, IGNITE_B]),
    ]);
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(&[(IGNITE_B, "changed")]));
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(&[("docs/notes.md", "unrelated")]));

    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(
        *world.gate.passes.lock().unwrap(),
        [
            vec!["rel:independent", "rel:dependency", "rel:consumer"],
            vec!["rel:dependency", "rel:consumer"],
        ]
    );
    assert_eq!(comments(&world).len(), 2);
    assert!(reply.text.contains("in pass 3 ("), "{}", reply.text);
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    let history = world.git.repo.lock().unwrap().history.clone();
    assert_eq!(world.git.parent_of(&pushes[0].1), Some(history[2].clone()));
}

/// A landing by verdict with a daemon database, on a base where `unit:build` does not build.
/// The build does not say why, so its first landing is refused, and the repair lands while its
/// gate runs.
fn refused_on_a_broken_base() -> super::World {
    use super::verdict::in_verdict_mode;
    let mut world = in_verdict_mode(super::world_with_checks(vec![
        ("unit:a", vec!["a.txt", "b.txt"]),
        ("unit:build", vec!["b.txt"]),
    ]));
    let db = ignite_store::local::open_in_memory().unwrap();
    let clock = world.clock.clone();
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: Some(Arc::new(Mutex::new(db))),
    });
    world.hub.hub.set_open_regressions(Vec::new());
    world.gate.silent_builds.store(true, Ordering::SeqCst);
    world
        .gate
        .unbuildable_with
        .lock()
        .unwrap()
        .push(("unit:build", vec![("b.txt", "broken")]));
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let git = world.git.clone();
    world.queue_hook(move || git.land_other(&[("b.txt", "repaired")]));

    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 1);
    world
}

#[test]
fn a_retry_after_a_broken_build_moves_to_the_newer_base_before_building_again() {
    let world = refused_on_a_broken_base();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    // One gate failed to build on the old base, and the only other one ran on the repair.
    assert_eq!(world.gate.passes.lock().unwrap().len(), 2);
    let history = world.git.repo.lock().unwrap().history.clone();
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    assert_eq!(
        world.git.parent_of(&pushes[0].1),
        history.iter().rev().nth(1).cloned()
    );
}

#[test]
fn a_change_that_still_fails_on_the_newer_base_is_not_published() {
    let world = refused_on_a_broken_base();
    // The change breaks `unit:a`, which the repaired base gives a new input hash.
    world
        .gate
        .failing
        .lock()
        .unwrap()
        .insert("unit:a".to_owned());

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["failures"][0]["check"], "unit:a");
    assert!(world.git.pushes().is_empty());
}

/// Lands an edit of `a.txt` to `mine` in `mode`. While the gate waits to run its first check,
/// another machine lands `theirs`, which conflicts with it. Once the landing has ended the gate
/// for that, `then` runs, before the landing looks at `staging` again.
fn conflicts_during_the_gate(
    mode: LandMode,
    then: impl FnOnce(&TestGit) + Send + 'static,
) -> (World, Reply) {
    let mut world = world();
    world.ctx.config.land.mode = mode;
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    let git = world.git.clone();
    world.queue_hook(move || {
        // The first replay onto the new tip fails, and the landing must try it again.
        git.failed_replays.store(1, Ordering::SeqCst);
        git.land_other(&[("a.txt", "theirs")]);
        wait_until_ended();
        then(&git);
    });
    let (activity, reply) = in_activity(|| world.land_as("tree-01", "local_a"));
    // The landing withdraws its own stop, so the server keeps its reply.
    assert!(!activity.stop_requested());
    assert_eq!(world.hub.holder("staging"), None);
    (world, reply)
}

/// Holds a check open until the landing ends it. Only a hang ends the wait otherwise.
fn wait_until_ended() {
    let activity = crate::steps::current().expect("the landing's activity");
    assert!(activity.wait_stop_requested(Duration::from_secs(120)));
}

/// The four checks of [`world`], as a gate that nothing ended runs them.
const WHOLE_GATE: [&str; 4] = ["unit:a", "unit:b", "unit:both", "unit:c"];

const MODES: [LandMode; 2] = [LandMode::Strict, LandMode::Verdict];

#[test]
fn a_tip_that_conflicts_during_the_gate_saves_its_checks_and_names_the_conflict() {
    for mode in MODES {
        let (world, reply) = conflicts_during_the_gate(mode, |_| {});

        assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
        assert!(
            reply.text.contains("conflicts in 1 files"),
            "{}",
            reply.text
        );
        assert!(reply.text.contains("a.txt"), "{}", reply.text);
        // None of the four checks ran.
        assert_eq!(*world.gate.passes.lock().unwrap(), [[""; 0]]);
        assert!(world.git.pushes().is_empty());
    }
}

/// `staging` can take back the commit that conflicts while the ended gate winds down.
#[test]
fn a_conflict_that_is_gone_when_the_gate_has_ended_lands_after_a_whole_gate_on_the_new_tip() {
    for mode in MODES {
        let (world, reply) =
            conflicts_during_the_gate(mode, |git| git.land_other(&[("a.txt", "a")]));

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let passes = world.gate.passes.lock().unwrap().clone();
        assert_eq!(passes, [&[][..], &WHOLE_GATE[..]]);
        let pushes = world.git.pushes();
        assert_eq!(pushes.len(), 1);
        // It is on the revert, and the gate ran on that very commit.
        let repo = world.git.repo.lock().unwrap();
        let [.., reverted, landed] = &repo.history[..] else {
            panic!("nothing landed")
        };
        assert_eq!((landed, &repo.parent[landed]), (&pushes[0].1, reverted));
    }
}

#[test]
fn a_conflict_that_moved_to_another_file_is_named_as_the_newest_tip_has_it() {
    for mode in MODES {
        let (world, reply) = conflicts_during_the_gate(mode, |git| {
            // The worker commits meanwhile, and the new commit conflicts in `c.txt` only.
            let tree = Path::new("/ignite-test-trees/tree-01");
            git.commit_on(tree, &[("a.txt", "theirs"), ("c.txt", "mine")]);
            git.land_other(&[("c.txt", "theirs")]);
        });

        assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
        assert!(reply.text.contains("c.txt"), "{}", reply.text);
        assert!(!reply.text.contains("a.txt"), "{}", reply.text);
        assert!(world.git.pushes().is_empty());
    }
}

#[test]
fn a_branch_whose_worker_resolved_the_conflict_during_the_gate_is_not_told_of_it() {
    for mode in MODES {
        let (world, reply) = conflicts_during_the_gate(mode, |git| {
            let tree = Path::new("/ignite-test-trees/tree-01");
            git.commit_on(tree, &[("a.txt", "theirs"), ("c.txt", "mine")]);
        });

        assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
        assert!(
            reply.text.contains("the branch moved from"),
            "{}",
            reply.text
        );
        assert!(!reply.text.contains("a.txt"), "{}", reply.text);
        // Nothing gated the new commit, so it does not land.
        assert!(world.git.pushes().is_empty());
    }
}

/// The checks that refused the last landing run before the gate. In an exact-tip landing they
/// ran to their end although the change could no longer land.
#[test]
fn a_tip_that_conflicts_ends_the_checks_that_run_before_the_gate() {
    for mode in MODES {
        let (world, _db) = world_with_db(mode);
        refused_then_edited(&world, "fixed");
        world.git.repo.lock().unwrap().overlaps_conflict = true;
        let git = world.git.clone();
        world.gate.during_recheck(move || {
            git.land_other(&[("a.txt", "theirs")]);
            wait_until_ended();
        });

        let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

        assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
        assert!(reply.text.contains("a.txt"), "{}", reply.text);
        // The gate that followed them ran no check.
        assert!(
            world.gate.passes.lock().unwrap()[1..]
                .iter()
                .all(Vec::is_empty)
        );
        assert!(world.git.pushes().is_empty());
    }
}

/// `t.1` edits `a.txt` and `staging` has moved to a commit that conflicts with it before the
/// landing begins. Just after the landing finds a conflict, another machine lands the next of
/// `then`.
fn conflicts_before_the_gate(
    mode: LandMode,
    then: &[&[(&'static str, &'static str)]],
) -> (World, Reply) {
    let mut world = world();
    world.ctx.config.land.mode = mode;
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("a.txt", "theirs")]);
    let next = then.iter().map(|changes| changes.to_vec());
    world.git.landed_after_conflict.lock().unwrap().extend(next);
    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));
    assert_eq!(world.hub.holder("staging"), None);
    (world, reply)
}

/// Asserts that `reply` hands back the conflict in `a.txt` with the commit `staging` is at.
fn assert_names_the_newest_tip(world: &World, reply: &Reply) {
    assert_eq!(reply.exit, Exit::Conflict, "{}", reply.text);
    let newest = &world.git.tip_now().as_str()[..7].to_owned();
    let named = format!("rebasing onto staging {newest} conflicts in 1 files");
    assert!(reply.text.contains(&named), "{newest}: {}", reply.text);
    assert_eq!(reply.text.matches("conflicts in").count(), 1);
    assert!(reply.text.contains("a.txt"), "{}", reply.text);
    let fetch = "git fetch origin staging, git rebase origin/staging";
    assert!(reply.text.contains(fetch), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
}

/// The reply once named the tip read before the rebase. The worker resolved the conflict with
/// that commit, and the next landing was refused for the commit that had landed meanwhile.
#[test]
fn a_conflict_that_lasts_through_later_moves_names_the_newest_tip() {
    for mode in MODES {
        let moves: [&[_]; 2] = [&[("c.txt", "one")], &[("a.txt", "newest")]];
        let (world, reply) = conflicts_before_the_gate(mode, &moves);

        assert_names_the_newest_tip(&world, &reply);
        assert!(world.gate.passes.lock().unwrap().is_empty());
    }
}

#[test]
fn a_conflict_that_a_later_move_takes_away_lands_in_the_same_run_after_a_whole_gate() {
    for mode in MODES {
        let (world, reply) = conflicts_before_the_gate(mode, &[&[("a.txt", "a")]]);

        assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        let passes = world.gate.passes.lock().unwrap().clone();
        assert_eq!(passes, [&WHOLE_GATE[..]]);
        let pushes = world.git.pushes();
        assert_eq!(pushes.len(), 1);
        let repo = world.git.repo.lock().unwrap();
        let [.., reverted, landed] = &repo.history[..] else {
            panic!("nothing landed")
        };
        assert_eq!((landed, &repo.parent[landed]), (&pushes[0].1, reverted));
    }
}

/// `staging` can move once more while the landing confirms the conflict that ended its gate.
#[test]
fn a_tip_that_moves_while_a_conflict_is_confirmed_is_the_one_that_is_named() {
    for mode in MODES {
        let (world, reply) = conflicts_during_the_gate(mode, |git| {
            git.land_other(&[("a.txt", "second")]);
            let mut next = git.landed_after_conflict.lock().unwrap();
            next.push_back(vec![("c.txt", "third")]);
        });

        assert_names_the_newest_tip(&world, &reply);
    }
}

/// Has `unit:both` build with the change or with the newest tip, but not with both, and has the
/// conflict in `a.txt` go away in the commit that makes that tip.
fn breaks_on_the_tip_without_the_conflict(mode: LandMode) -> World {
    let mut world = world();
    world.ctx.config.land.mode = mode;
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("unit");
    let together = vec![("a.txt", "mine"), ("b.txt", "newest")];
    let mut broken = world.gate.unbuildable_with.lock().unwrap();
    broken.push(("unit:both", together));
    drop(broken);
    world.git.repo.lock().unwrap().overlaps_conflict = true;
    let gone = vec![("a.txt", "a"), ("b.txt", "newest")];
    let mut next = world.git.landed_after_conflict.lock().unwrap();
    next.push_back(gone);
    drop(next);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world
}

fn assert_refused_for_the_break(world: &World) {
    let (_, reply) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(reply.text.contains("unit:both"), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_change_that_breaks_on_the_tip_without_the_conflict_is_not_published() {
    for mode in MODES {
        let world = breaks_on_the_tip_without_the_conflict(mode);
        world.git.land_other(&[("a.txt", "theirs")]);

        assert_refused_for_the_break(&world);
    }
}

/// The gate passed on the older base before `staging` moved. That pass says nothing about the
/// file that the newest tip changed too.
#[test]
fn a_gate_that_passed_before_the_conflict_does_not_vouch_for_the_newest_tip() {
    let world = breaks_on_the_tip_without_the_conflict(LandMode::Verdict);
    let git = world.git.clone();
    world.queue_hook(move || git.land_other(&[("a.txt", "theirs")]));

    assert_refused_for_the_break(&world);
    assert_eq!(*world.gate.passes.lock().unwrap(), [&WHOLE_GATE[..]]);
}

/// A landing by verdict that meets two failed builds on two tips. The library does not build on
/// its first base. The next tip repairs that and breaks the client. Its build does not say why, which refuses the landing.
fn refused_by_a_second_broken_build() -> World {
    let mut world = super::verdict::in_verdict_mode(super::world_with_checks(vec![
        ("lint:style", vec!["a.txt"]),
        ("format:tree", vec!["a.txt", "f.txt"]),
        ("unit:rules", vec!["a.txt", "b.txt"]),
        ("library:build", vec!["c.txt"]),
        ("client:build", vec!["d.txt"]),
    ]));
    let db = ignite_store::local::open_in_memory().unwrap();
    Arc::get_mut(&mut world.landing).unwrap().emergency_db = Some(Arc::new(Mutex::new(db)));
    let builds = ["unit", "library", "client"];
    world.gate.builds.lock().unwrap().extend(builds);
    world.gate.silent_builds.store(true, Ordering::SeqCst);
    world.gate.unbuildable_with.lock().unwrap().extend([
        ("library:build", vec![("c.txt", "broken")]),
        ("client:build", vec![("d.txt", "broken")]),
    ]);
    world.git.land_other(&[("c.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world
        .git
        .land_other(&[("c.txt", "fixed"), ("d.txt", "broken")]);

    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(world.git.pushes().is_empty());
    world
}

/// The families each gate judged. A family that a gate answers from the cache is listed here
/// too, because the gate still had to list its checks.
fn judged(world: &World) -> Vec<Vec<String>> {
    let gates = world.gate.judged.lock().unwrap();
    gates.iter().map(|(_, families)| families.clone()).collect()
}

/// The third gate keeps the passes of the first across both moves of the tip. It judges the
/// client, which has not built yet, and the formatting, whose input the second move changed.
#[test]
fn a_second_tip_after_failed_builds_judges_only_the_failed_and_the_changed_families() {
    let world = refused_by_a_second_broken_build();
    world
        .git
        .land_other(&[("d.txt", "fixed"), ("f.txt", "changed")]);
    let tip = world.git.tip_now();

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let gates = judged(&world);
    assert_eq!(
        gates,
        [
            vec!["lint", "format", "unit", "library", "client"],
            vec!["library", "client"],
            vec!["format", "client"],
        ]
    );
    // Three whole gates would judge 15.
    assert_eq!(gates.concat().len(), 9);
    let pushes = world.git.pushes();
    assert_eq!(pushes.len(), 1);
    assert_eq!(world.git.parent_of(&pushes[0].1), Some(tip));
}

#[test]
fn a_changed_dependency_that_now_fails_refuses_the_landing_on_the_second_tip() {
    let world = refused_by_a_second_broken_build();
    // The landed edit and the change each work alone and fail together.
    let both = ("format:tree", vec![("a.txt", "mine"), ("f.txt", "changed")]);
    world.gate.unbuildable_with.lock().unwrap().push(both);
    world
        .git
        .land_other(&[("d.txt", "fixed"), ("f.txt", "changed")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(judged(&world)[2], ["format", "client"]);
    assert_eq!(reply.json.unwrap()["failures"][0]["check"], "format:tree");
    assert!(world.git.pushes().is_empty());
}

/// The landing runs the build that failed last before anything else, so no third gate starts.
#[test]
fn a_build_that_still_fails_on_the_second_tip_refuses_the_landing() {
    let world = refused_by_a_second_broken_build();
    world.git.land_other(&[("z.txt", "unrelated")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(judged(&world).len(), 2, "{}", reply.text);
    assert_eq!(reply.json.unwrap()["failures"][0]["check"], "client:build");
    assert!(world.git.pushes().is_empty());
    assert!(world.hub.hub.stored_verdicts().is_empty());
}
