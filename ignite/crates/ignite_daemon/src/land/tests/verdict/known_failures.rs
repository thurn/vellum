//! Reusing known staging regressions (`held_by`) and settled base failures (`still_fails`)
//! before running base-comparison replays on an older base or moved tip.

use ignite_core::config::Os;
use ignite_core::ids::{CheckName, Commit, TicketId};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{ComparedCheck, ComparisonRequest, ComparisonStep};
use ignite_core::traits::Hub;

use super::super::World;
use super::broken_b;

fn broken_with_db() -> World {
    let world = broken_b();
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    world
}

fn open_regression(world: &World, bad: &Commit) {
    let db = world.hub.comparison_db.lock().unwrap();
    let conn = db.as_ref().unwrap();
    conn.execute(
        "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version)
         VALUES ('Trepair', 'Regression', 'open', 'x', 't', 'x', 0)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('unit:both', 'Trepair', ?1, ?1, 'open')",
        [bad.as_str()],
    )
    .unwrap();
}

fn record_failure(world: &World, commit: &Commit, inputs: &[&str]) {
    let os = Os::current().unwrap();
    let check: CheckName = "unit:both".parse().unwrap();
    let ticket: TicketId = "Tother".parse().unwrap();
    world
        .hub
        .comparisons(&ComparisonRequest {
            ticket: ticket.clone(),
            os,
            step: ComparisonStep::Begin {
                commit: commit.clone(),
                checks: vec![check.clone()],
            },
        })
        .unwrap();
    world
        .hub
        .comparisons(&ComparisonRequest {
            ticket,
            os,
            step: ComparisonStep::End {
                commit: commit.clone(),
                checks: vec![check.clone()],
                verdicts: vec![ComparedCheck {
                    express: None,
                    check,
                    outcome: Outcome::Fail,
                    failed_key: None,
                    platform: Some(os),
                    inputs: inputs.iter().map(|s| (*s).to_owned()).collect(),
                    output: "failed on staging".into(),
                }],
            },
        })
        .unwrap();
}

fn runs(world: &World) -> usize {
    world.gate.checks_runs.lock().unwrap().len()
}

/// A gate on an older base fails on a check whose open regression was filed at a newer tip.
/// Leaving it to the replay skips both the base comparison at the old base and the replay build.
#[test]
fn older_base_gate_skips_comparison_when_open_regression_holds_check_at_tip() {
    let world = broken_with_db();
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("c.txt", "later")]);
    let tip = world.git.tip_now();
    open_regression(&world, &tip);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("unit:both already fails on staging (Trepair)"),
        "{}",
        reply.text
    );
    assert_eq!(runs(&world), 0, "zero base-comparison or replay builds");
}

/// A check left to the replay already has a settled base failure (`still_fails`) from another
/// landing at an ancestor of the tip. A fleet landing files it before running the replay.
#[test]
fn replay_skips_build_when_settled_base_failure_answers_at_tip() {
    let world = broken_with_db();
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("c.txt", "seen")]);
    let seen = world.git.tip_now();
    record_failure(&world, &seen, &["b.txt", "c.txt"]);
    world.git.land_other(&[("c.txt", "later")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(runs(&world), 0, "zero base-comparison or replay builds");
    assert_eq!(world.hub.hub.regressions().len(), 1);
}

/// While a replay runs on `onto`, `staging` advances to a tip where an open regression holds the
/// failing check. The landing skips the base comparison at the stale `onto`, moves to the new
/// tip, and skips the replay build there as well.
#[test]
fn replay_failure_skips_stale_base_comparison_when_open_regression_arrives_at_newer_tip() {
    let mut world = broken_with_db();
    world.ctx.config.land.recheck_on_overlap = vec!["unit:both".parse().unwrap()];
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world
        .git
        .land_other(&[("a.txt", "other"), ("b.txt", "broken")]);
    let git = world.git.clone();
    let hub = world.hub.clone();
    world
        .gate
        .on_replay_listing
        .lock()
        .unwrap()
        .push_back(Box::new(move || {
            git.land_other(&[("c.txt", "later")]);
            let tip = git.tip_now();
            let db = hub.comparison_db.lock().unwrap();
            let conn = db.as_ref().unwrap();
            conn.execute(
                "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version)
                 VALUES ('Trepair', 'Regression', 'open', 'x', 't', 'x', 0)",
                [],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
                 VALUES ('unit:both', 'Trepair', ?1, ?1, 'open')",
                [tip.as_str()],
            )
            .unwrap();
        }));

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("unit:both already fails on staging (Trepair)"),
        "{}",
        reply.text
    );
    assert_eq!(
        runs(&world),
        1,
        "only the initial replay before the regression existed; zero base-comparison runs"
    );
}

/// The package was red when the gate began. Staging can fix it before
/// the replay without closing the ticket that holds several regressions.
#[test]
fn an_open_package_regression_cannot_excuse_a_new_warning_on_replay() {
    for fixed in [true, false] {
        let world = broken_with_db();
        world.gate.package_families.lock().unwrap().push("unit");
        world.git.land_other(&[("b.txt", "broken")]);
        open_regression(&world, &world.git.tip_now());
        world
            .gate
            .broken_by
            .lock()
            .unwrap()
            .push(("unit:both", "a.txt", "mine"));
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
        if fixed {
            world.git.land_other(&[("b.txt", "fixed")]);
        } else {
            world.git.land_other(&[("c.txt", "later")]);
        }

        let reply = world.land_as("tree-01", "local_a");
        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        assert!(world.git.pushes().is_empty());
        assert!(runs(&world) > 0);
    }
}
