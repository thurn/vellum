//! A pool worker's landing that the hub moves to a faster machine stops before it gates, and
//! one the hub keeps lands as before.

use std::sync::{Arc, Mutex};

use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::landing_move::MoveTarget;

use super::{Landing, Records, world};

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
/// Its first landing is refused for that build, and the repair lands while its gate runs.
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
