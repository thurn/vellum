//! A build that fails in the landing's gate is compared with the same build at the base. The
//! landing is refused unless `staging` has every compiler error of the change, so a change that
//! does not compile never lands, and `staging` that does not compile holds back no other change.

use std::sync::{Arc, Mutex};

use ignite_core::protocol::client::{Exit, Reply};
use ignite_store::local::land_refusals;

use super::{World, in_verdict_mode};
use crate::land::tests::world_with_checks;

/// `lint:lib` does not compile where `b.txt` holds "broken", nor where `a.txt` holds "wrong".
fn world() -> World {
    let world = in_verdict_mode(world_with_checks(vec![
        ("lint:lib", vec!["a.txt", "b.txt"]),
        ("unit:a", vec!["a.txt"]),
    ]));
    world.hub.hub.set_open_regressions(Vec::new());
    world.gate.unbuildable_with.lock().unwrap().extend([
        ("lint:lib", vec![("b.txt", "broken")]),
        ("lint:lib", vec![("a.txt", "wrong")]),
    ]);
    world
}

/// Lands `change` on a tip whose `b.txt` holds `staging`.
fn land(world: &World, staging: &'static str, change: &[(&str, &str)]) -> Reply {
    world.git.land_other(&[("b.txt", staging)]);
    world.hold("tree-01", "t.1", "local_a", change);
    world.land_as("tree-01", "local_a")
}

fn assert_refused(world: &World, reply: &Reply) {
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(!reply.text.contains("all passed"), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
    assert!(world.hub.hub.stored_verdicts().is_empty());
}

#[test]
fn a_change_that_does_not_compile_is_refused_when_its_base_does() {
    let world = world();
    let reply = land(&world, "fine", &[("a.txt", "wrong")]);

    assert_refused(&world, &reply);
    assert!(
        reply.text.contains("its build succeeds on staging"),
        "{}",
        reply.text
    );
}

/// Nothing is known of the base: the run there gives no verdict.
#[test]
fn a_change_that_does_not_compile_is_refused_when_its_base_has_no_result() {
    let world = world();
    let unknown = ("lint:lib", "b.txt", "unknown");
    world.gate.incomplete_by.lock().unwrap().push(unknown);
    let reply = land(&world, "unknown", &[("a.txt", "wrong")]);

    assert_refused(&world, &reply);
    assert!(reply.text.contains("no conclusive"), "{}", reply.text);
}

#[test]
fn a_change_with_only_the_errors_of_staging_lands() {
    let world = world();
    let reply = land(&world, "broken", &[("a.txt", "mine")]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let known = "lint:lib does not compile on staging";
    assert!(reply.text.contains(known), "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn a_change_that_adds_an_error_to_those_of_staging_is_refused() {
    let world = world();
    let reply = land(&world, "broken", &[("a.txt", "wrong")]);

    assert_refused(&world, &reply);
    let own = "error: a.txt does not compile";
    assert!(reply.text.contains(own), "{}", reply.text);
}

#[test]
fn a_repair_of_a_staging_that_does_not_compile_lands() {
    let world = world();
    let reply = land(&world, "broken", &[("b.txt", "repaired")]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
}

/// The next landing of a refused ticket first runs the lint that failed, before its gate.
#[test]
fn a_retry_is_judged_by_the_same_rule() {
    for (staging, change, lands) in [
        ("fine", "wrong", false),
        ("broken", "wrong", false),
        ("broken", "mine", true),
    ] {
        let mut world = world();
        world.ctx.config.land.recheck_failures_first = true;
        let db = ignite_store::local::open_in_memory().unwrap();
        land_refusals::record(&db, "t.1", "lint:lib", &"a".repeat(40), 0).unwrap();
        let landing = Arc::get_mut(&mut world.landing).unwrap();
        landing.emergency_db = Some(Arc::new(Mutex::new(db)));
        let reply = land(&world, staging, &[("a.txt", change)]);

        if lands {
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
        } else {
            assert_refused(&world, &reply);
            assert!(world.gate.judged.lock().unwrap().is_empty());
        }
    }
}

/// The gate passed on an older base, and `staging` stopped compiling since. The replay has the
/// error of `staging` and one that only the change and a commit since make together.
#[test]
fn a_replay_that_adds_an_error_to_those_of_staging_is_refused() {
    let mut world = world();
    world.ctx.config.land.recheck_builds = true;
    world.gate.builds.lock().unwrap().push("lint");
    let together = ("lint:lib", vec![("a.txt", "mine"), ("b.txt", "broken")]);
    world.gate.unbuildable_with.lock().unwrap().push(together);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("b.txt", "broken")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let own = "error: a.txt with b.txt does not compile";
    assert!(reply.text.contains(own), "{}", reply.text);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_landing_reports_a_broken_staging_and_names_the_ticket() {
    let world = world();
    world.hub.file_broken_builds_as("t.9");
    let reply = land(&world, "broken", &[("a.txt", "mine")]);

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    let known = "either; t.9 is filed to repair it, so do not repair it here";
    assert!(reply.text.contains(known), "{}", reply.text);
    let reports = world.hub.broken_builds();
    let report = &reports[0];
    assert_eq!(report.check.as_str(), "lint:lib");
    let errors = report.errors.iter().map(String::as_str).collect::<Vec<_>>();
    assert_eq!(errors, ["error: b.txt does not compile"]);
}

#[test]
fn a_refusal_names_the_ticket_of_a_broken_staging() {
    let world = world();
    world.hub.file_broken_builds_as("t.9");
    let reply = land(&world, "broken", &[("a.txt", "wrong")]);

    assert_refused(&world, &reply);
    assert!(reply.text.contains("t.9 is filed"), "{}", reply.text);
}
