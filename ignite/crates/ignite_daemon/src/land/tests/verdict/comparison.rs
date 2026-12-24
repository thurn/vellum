//! What a landing by verdict learns from the hub before it builds `staging` to compare a failing
//! check: an open regression, or the comparison another landing makes.

use std::path::Path;
use std::sync::Arc;

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{
    BaselineResolution, ComparedCheck, ComparisonRequest, ComparisonStep,
};
use ignite_core::traits::Hub;

use super::super::World;
use super::broken_b;
use crate::land::Landing;

/// [`broken_b`] with a hub that shares comparisons, and `unit:both` broken on `staging`. Returns
/// the commit that broke it.
fn broken_on_staging() -> (World, Commit) {
    let world = broken_b();
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    world.git.land_other(&[("b.txt", "broken")]);
    let bad = world.git.tip_now();
    (world, bad)
}

/// The hub holds an open regression of `unit:both`, first bad at `bad`, on a ticket that has
/// landed `repairs`.
fn open_regression(world: &World, bad: &Commit, repairs: &[&Commit]) {
    let db = world.hub.comparison_db.lock().unwrap();
    let conn = db.as_ref().unwrap();
    let commits: Vec<&str> = repairs.iter().map(|c| c.as_str()).collect();
    conn.execute(
        "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version,
                              landed)
         VALUES ('Trepair', 'Regression', 'open', 'x', 't', 'x', 0, ?1)",
        [serde_json::json!({ "commits": commits }).to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('unit:both', 'Trepair', ?1, ?1, 'open')",
        [bad.as_str()],
    )
    .unwrap();
}

/// How many times a landing ran checks on a replay or on `staging`.
fn runs(world: &World) -> usize {
    world.gate.checks_runs.lock().unwrap().len()
}

fn land(world: &World, mine: &str) -> ignite_core::protocol::client::Reply {
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", mine)]);
    world.land_as("tree-01", "local_a")
}

#[test]
fn a_check_with_an_open_regression_is_known_to_fail_without_building_staging() {
    let (world, bad) = broken_on_staging();
    open_regression(&world, &bad, &[]);
    world
        .git
        .land_other(&[("b.txt", "broken"), ("c.txt", "later")]);

    let reply = land(&world, "mine");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("(Trepair)"), "{}", reply.text);
    assert_eq!(runs(&world), 0);
    assert!(world.hub.hub.regressions().is_empty());
}

/// The base is older than the tip, so the gate leaves the check to the replay. It used to run
/// there and on `staging` in every pass, whatever regression the hub held.
#[test]
fn a_check_left_to_the_replay_does_not_run_there_while_its_regression_is_open() {
    let (world, bad) = broken_on_staging();
    open_regression(&world, &bad, &[]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("c.txt", "later")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(
        reply
            .text
            .contains("unit:both already fails on staging (Trepair)"),
        "{}",
        reply.text
    );
    assert_eq!(runs(&world), 0);
}

/// A change that edits the check's own file may be what makes it pass or fail, so the check
/// runs on the replayed commit. `staging` is still not built.
#[test]
fn a_check_the_change_edits_still_runs_on_the_replay() {
    let (world, bad) = broken_on_staging();
    open_regression(&world, &bad, &[]);
    world.gate.edited.lock().unwrap().push("unit:both");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.git.land_other(&[("c.txt", "later")]);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(runs(&world), 1, "the replay alone");
}

/// A regression whose ticket landed since the check failed may be fixed, and one that failed at
/// a commit `staging` does not hold says nothing about it. The change breaks the check, which
/// passes on `staging`, so both landings are refused.
#[test]
fn a_regression_that_may_be_fixed_or_is_not_of_staging_does_not_excuse_the_change() {
    for elsewhere in [false, true] {
        let (world, bad) = broken_on_staging();
        let broken = ("unit:both", "a.txt", "bad");
        world.gate.broken_by.lock().unwrap().push(broken);
        world.git.land_other(&[("b.txt", "fixed")]);
        let fix = world.git.tip_now();
        if elsewhere {
            open_regression(&world, &"e".repeat(40).parse().unwrap(), &[]);
        } else {
            open_regression(&world, &bad, &[&fix]);
        }

        let reply = land(&world, "bad");

        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        assert!(
            reply.text.contains("the failure is this change's"),
            "{}",
            reply.text
        );
        assert!(world.git.pushes().is_empty());
        assert_eq!(runs(&world), 1);
    }
}

#[test]
fn a_failure_nobody_recorded_without_the_change_refuses_it() {
    let world = broken_b();
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    let broken = ("unit:both", "a.txt", "bad");
    world.gate.broken_by.lock().unwrap().push(broken);

    let reply = land(&world, "bad");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(world.git.pushes().is_empty());
    assert_eq!(runs(&world), 1);
}

/// Two cloud landings, whose failure only the fleet can verify, so the first leaves no
/// regression behind. The second reads the first's verdict and reports it with its own key.
#[test]
fn two_landings_that_need_the_same_comparison_build_staging_once() {
    let (world, _) = broken_on_staging();
    let verification = || BaselineResolution::Verification {
        ticket: "Tverify".parse().unwrap(),
    };
    *world.hub.cloud_baselines.lock().unwrap() = Some([verification(), verification()].into());
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    world.hold("tree-02", "t.2", "local_b", &[("a.txt", "yours")]);

    let first = world.land_as("tree-01", "local_a");
    let second = world.land_as("tree-02", "local_b");

    for reply in [first, second] {
        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        assert!(reply.text.contains("Tverify"), "{}", reply.text);
    }
    assert_eq!(runs(&world), 1);
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].key, reports[1].key);
    assert_ne!(reports[0].candidate_hash, reports[1].candidate_hash);
}

/// Another landing compares the check when this one asks, so this one waits for the verdict,
/// without the `staging` lease.
#[test]
fn a_landing_waits_for_the_comparison_another_one_is_making() {
    let (mut world, bad) = broken_on_staging();
    let check = "unit:both".parse().unwrap();
    let ask = |step| ComparisonRequest {
        ticket: "t.2".parse().unwrap(),
        os: Os::current().unwrap(),
        step,
    };
    let begin = ask(ComparisonStep::Begin {
        commit: bad.clone(),
        checks: vec![check],
    });
    let granted = world.hub.comparisons(&begin).unwrap();
    assert_eq!(granted.checks.len(), 1);
    world.git.check_out(Path::new("/other"), &bad);
    let failed = super::super::fakes::key(
        &world.ctx,
        Path::new("/other"),
        "unit:both",
        &["a.txt", "b.txt"],
    );
    let end = ask(ComparisonStep::End {
        commit: bad,
        checks: vec![failed.check.clone()],
        verdicts: vec![ComparedCheck {
            check: failed.check.clone(),
            outcome: Outcome::Fail,
            failed_key: Some(failed),
            platform: None,
            inputs: vec!["a.txt".to_owned(), "b.txt".to_owned()],
            output: "broken".to_owned(),
        }],
    });
    let (hub, clock) = (world.hub.clone(), world.clock.clone());
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: world.landing.records.clone(),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| {
            assert_eq!(hub.holder("staging"), None);
            clock.advance(seconds);
            hub.comparisons(&end).unwrap();
        }),
        emergency_db: None,
    });

    let reply = land(&world, "mine");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(runs(&world), 0);
    assert_eq!(world.hub.hub.regressions().len(), 1);
}

/// Most of a check's inputs are directories. A verdict made before a file inside one changed says
/// nothing about the newer commit, so the landing runs the check there itself. One landing used
/// to report such a verdict with the old commit's input hash.
#[test]
fn a_verdict_from_before_a_change_inside_an_input_directory_is_not_used() {
    for (changed, runs_here) in [("lib/deep/b.txt", 1), ("library/b.txt", 0)] {
        let (world, bad) = broken_on_staging();
        let check: ignite_core::ids::CheckName = "unit:both".parse().unwrap();
        world.git.check_out(Path::new("/other"), &bad);
        let failed = super::super::fakes::key(
            &world.ctx,
            Path::new("/other"),
            "unit:both",
            &["a.txt", "b.txt"],
        );
        let ask = |step| ComparisonRequest {
            ticket: "t.2".parse().unwrap(),
            os: Os::current().unwrap(),
            step,
        };
        let checks = vec![check.clone()];
        let begin = ComparisonStep::Begin {
            commit: bad.clone(),
            checks: checks.clone(),
        };
        world.hub.comparisons(&ask(begin)).unwrap();
        let verdict = ComparedCheck {
            check,
            outcome: Outcome::Fail,
            failed_key: Some(failed),
            platform: None,
            inputs: vec!["b.txt".to_owned(), "lib".to_owned()],
            output: "broken".to_owned(),
        };
        let end = ComparisonStep::End {
            commit: bad,
            checks,
            verdicts: vec![verdict],
        };
        world.hub.comparisons(&ask(end)).unwrap();
        world.git.land_other(&[(changed, "later")]);

        let reply = land(&world, "mine");

        assert_eq!(reply.exit, Exit::Success, "{changed}: {}", reply.text);
        assert_eq!(runs(&world), runs_here, "{changed}");
    }
}
