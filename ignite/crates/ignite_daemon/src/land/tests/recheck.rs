//! A landing after a gate that refused the change for its own failures runs those checks alone
//! first (see `land::recheck_first`).

use std::sync::{Arc, Mutex};

use ignite_core::config::LandMode;
use ignite_core::protocol::client::Exit;
use ignite_store::local::land_refusals;

use super::{Landing, Records, World, world};

/// The world's landing with a daemon database, where the failures of a refused gate are kept,
/// and `unit:a` failing wherever `a.txt` holds "broken" or "still broken". The hub knows of no
/// open regression.
fn world_with_db(mode: LandMode) -> (World, Arc<Mutex<rusqlite::Connection>>) {
    let mut world = world();
    world.ctx.config.land.mode = mode;
    let db = Arc::new(Mutex::new(ignite_store::local::open_in_memory().unwrap()));
    let clock = world.clock.clone();
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: Records::new(&world.records),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| clock.advance(seconds)),
        emergency_db: Some(db.clone()),
    });
    world.hub.hub.set_open_regressions(Vec::new());
    world.gate.broken_by.lock().unwrap().extend([
        ("unit:a", "a.txt", "broken"),
        ("unit:a", "a.txt", "still broken"),
    ]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "broken")]);
    (world, db)
}

/// Lands `t.1`, which its gate refuses for `unit:a`, then commits `text` into `a.txt`.
fn refused_then_edited(world: &World, text: &str) {
    let refused = world.land_as("tree-01", "local_a");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        refused.text.contains("the failure is yours"),
        "{}",
        refused.text
    );
    assert_eq!(world.gate.passes.lock().unwrap().len(), 1);
    let path = std::path::Path::new("/ignite-test-trees/tree-01");
    world.git.commit_on(path, &[("a.txt", text)]);
}

/// The checks the last `run_checks` ran, not answered from the cache.
fn last_checks_run(world: &World) -> Vec<String> {
    let runs = world.gate.checks_runs.lock().unwrap();
    runs.last().map_or_default(|(_, ran)| ran.clone())
}

#[test]
fn a_check_that_still_fails_refuses_the_next_landing_without_the_full_gate() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let (world, _db) = world_with_db(mode);
        refused_then_edited(&world, "still broken");

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::CheckFailed, "{mode:?}: {}", reply.text);
        assert!(reply.text.contains("ignite test unit:a"), "{}", reply.text);
        assert!(
            reply.text.contains("the failure is yours"),
            "{}",
            reply.text
        );
        assert_eq!(last_checks_run(&world), ["unit:a"], "{mode:?}");
        assert_eq!(
            world.gate.passes.lock().unwrap().len(),
            1,
            "{mode:?}: the full gate does not start"
        );
        assert!(world.git.pushes().is_empty());
    }
}

#[test]
fn a_recheck_that_passes_runs_the_full_gate_which_answers_it_from_the_cache_and_lands() {
    for mode in [LandMode::Strict, LandMode::Verdict] {
        let (world, db) = world_with_db(mode);
        refused_then_edited(&world, "fixed");

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{mode:?}: {}", reply.text);
        assert_eq!(last_checks_run(&world), ["unit:a"], "{mode:?}");
        let passes = world.gate.passes.lock().unwrap().clone();
        assert_eq!(passes.len(), 2, "{mode:?}: {passes:?}");
        assert!(
            !passes[1].iter().any(|check| check == "unit:a"),
            "{mode:?}: the full gate answers the recheck from the cache: {passes:?}"
        );
        let conn = db.lock().unwrap();
        assert_eq!(
            land_refusals::get(&conn, "t.1").unwrap(),
            None,
            "{mode:?}: the landed ticket's failures are forgotten"
        );
    }
}

#[test]
fn with_the_key_off_the_next_landing_runs_the_full_gate() {
    let (mut world, _db) = world_with_db(LandMode::Strict);
    world.ctx.config.land.recheck_failures_first = false;
    refused_then_edited(&world, "still broken");

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(world.gate.passes.lock().unwrap().len(), 2);
}

#[test]
fn a_check_with_another_tickets_open_regression_is_not_rechecked() {
    let (world, _db) = world_with_db(LandMode::Strict);
    refused_then_edited(&world, "still broken");
    world
        .hub
        .hub
        .set_open_regressions(vec![ignite_core::protocol::hub::OpenRegression {
            check: "unit:a".parse().unwrap(),
            ticket: "t.9".parse().unwrap(),
            off: false,
            retiring: false,
        }]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(world.gate.passes.lock().unwrap().len(), 2, "{}", reply.text);
}

#[test]
fn a_consumer_failure_on_the_moved_tip_blocks_publication() {
    use super::races::{CORE, IGNITE_B, cloud_ignite_change_with};

    let world = cloud_ignite_change_with(vec![
        ("rel:independent", vec![CORE]),
        ("rel:consumer", vec![CORE, IGNITE_B]),
    ]);
    let other = world.clone();
    world.queue_hook(move || other.git.land_other(&[(IGNITE_B, "new API")]));
    let other = world.clone();
    world.queue_hook(move || {
        other
            .gate
            .failing
            .lock()
            .unwrap()
            .insert("rel:consumer".to_owned());
    });

    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(
        *world.gate.passes.lock().unwrap(),
        [
            vec!["rel:independent", "rel:consumer"],
            vec!["rel:consumer"]
        ]
    );
    assert!(world.git.pushes().is_empty());
    assert!(super::release::released(&world).is_empty());
    assert!(world.landings().is_empty());
    assert!(reply.text.contains("rel:consumer"), "{}", reply.text);
    assert_eq!(
        reply.json.unwrap()["landing"]["passes"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}
