//! A cloud landing whose gate failure fails at the tip in its container too, and the hub's
//! answer to its baseline report: a fleet verification to wait for, a regression filed for the
//! check, or a fleet pass at the same tip, which leaves only the fleet able to judge the change.

use std::collections::VecDeque;

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{
    BaselineResolution, ComparedCheck, ComparisonRequest, ComparisonStep, ResultKey,
};
use ignite_core::time::Timestamp;
use ignite_core::traits::Clock;
use ignite_store::hub::staging_comparisons::{self, Place};

use super::World;
use super::base::broken;
use super::frozen::declare;
use super::watch::in_activity;
use crate::land::env::LandTrees;
use crate::steps;

fn verification() -> BaselineResolution {
    BaselineResolution::Verification {
        ticket: "Tverify".parse().unwrap(),
    }
}

/// A world in which `unit:both` fails on `staging` as well, the hub answers the landing's reports
/// with `replies` in order, and an unrelated change is ready to land.
fn waits_for_fleet(replies: Vec<BaselineResolution>) -> World {
    let world = broken("b.txt", "broken");
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    *world.hub.cloud_baselines.lock().unwrap() = Some(replies.into());
    world
}

/// Makes the hub answer the landing's questions with `answer`, given how many came before.
fn fleet_answers(
    world: &World,
    mut answer: impl FnMut(u32) -> BaselineResolution + Send + 'static,
) {
    let mut asked = 0;
    *world.hub.fleet_answer.lock().unwrap() = Some(Box::new(move || {
        asked += 1;
        answer(asked - 1)
    }));
}

fn waited_s(world: &World) -> i64 {
    (world.clock.now().millis() - Timestamp::EPOCH.millis()) / 1_000
}

/// The failure is confirmed on the third question. While the landing waits, it holds neither the
/// `staging` lease nor a landing tree, and no gate or check runs, so it has no cores.
#[test]
fn a_cloud_landing_waits_for_the_fleet_and_lands_in_the_same_command() {
    let world = waits_for_fleet(vec![
        verification(),
        BaselineResolution::Repair {
            ticket: "Trepair".parse().unwrap(),
        },
    ]);
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    let baseline = world.git.tip_now();
    let (hub, trees, gate) = (world.hub.clone(), world.trees.clone(), world.gate.clone());
    let tip = baseline.clone();
    let mut ran = None;
    fleet_answers(&world, move |asked| {
        assert_eq!(hub.holder("staging"), None);
        assert!(trees.landing_holders().unwrap().is_empty());
        let runs = (
            gate.passes.lock().unwrap().len(),
            gate.checks_runs.lock().unwrap().len(),
        );
        assert_eq!(*ran.get_or_insert(runs), runs);
        if asked < 2 {
            verification()
        } else {
            BaselineResolution::Moved { tip: tip.clone() }
        }
    });

    let (activity, landed) = in_activity(|| world.land_as("tree-01", "local_a"));

    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    assert!(
        landed.text.contains("unit:both (Trepair)"),
        "{}",
        landed.text
    );
    assert_eq!(waited_s(&world), 15);
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 1);
    assert!(activity.waited_for("verification").is_some());
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0], reports[1]);
    assert_eq!(reports[0].baseline, baseline);
    assert_eq!(reports[0].key.check.as_str(), "unit:both");
    assert_ne!(reports[0].key.hash, reports[0].candidate_hash);
    assert_eq!(world.git.pushes().len(), 1);
}

#[test]
fn a_fix_on_staging_ends_the_wait_without_an_answer_for_the_old_inputs() {
    let world = waits_for_fleet(vec![verification()]);
    let git = world.git.clone();
    fleet_answers(&world, move |asked| {
        assert_eq!(asked, 0, "polled for obsolete inputs");
        git.land_other(&[("b.txt", "fixed")]);
        verification()
    });
    let steps = steps::Steps::new(world.clock.clone());
    let activity = steps.begin(steps::Kind::Verb("land".into()), steps::Work::default());
    let _entered = activity.enter();
    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(world.git.pushes().len(), 1);
    assert_eq!(waited_s(&world), 10);
    let intervals = activity.wait_intervals();
    let waits = &intervals["verification"];
    assert_eq!(waits.len(), 1);
    assert_eq!(
        reply.json.unwrap()["landing"]["verification_waits"],
        serde_json::json!(waits)
    );
    for reason in ["unit:both", "Tverify", "POST /baseline-failure"] {
        assert!(waits[0].what.contains(reason), "{waits:?}");
    }
}

#[test]
fn a_fleet_pass_returns_the_failure_to_the_worker_at_once() {
    let world = waits_for_fleet(vec![verification()]);
    fleet_answers(&world, |_| BaselineResolution::Passed);

    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        refused
            .text
            .contains("a fleet machine has since passed unit:both"),
        "{}",
        refused.text
    );
    assert!(
        refused
            .text
            .contains("next     ignite release --needs fleet -m \"<note>\""),
        "{}",
        refused.text
    );
    assert!(!refused.text.contains("--hold-until"), "{}", refused.text);
    assert_eq!(waited_s(&world), 5);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_cloud_landing_without_an_answer_for_30_minutes_tells_its_worker_to_release() {
    let world = waits_for_fleet(vec![verification()]);

    let steps = steps::Steps::new(world.clock.clone());
    let activity = steps.begin(steps::Kind::Verb("land".into()), steps::Work::default());
    let _entered = activity.enter();
    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    let landing = &refused.json.unwrap()["landing"];
    let waits = &landing["verification_waits"];
    assert_eq!(waits.as_array().unwrap().len(), 1);
    assert_eq!(waits[0]["started"], serde_json::json!(Timestamp::EPOCH));
    assert_eq!(waits[0]["at"], serde_json::json!(world.clock.now()));
    for said in [
        "fleet verification is tracked in Tverify",
        "next     ignite release --hold-until Tverify -m \"<note>\"",
    ] {
        assert!(refused.text.contains(said), "{said}: {}", refused.text);
    }
    assert_eq!(waited_s(&world), 1_800);
    assert_eq!(world.hub.holder("staging"), None);
    assert!(world.git.pushes().is_empty());
}

/// Each answer is of no use by the time the landing compares the check again, so the hub asks
/// the fleet anew. The landing must end.
#[test]
fn a_cloud_landing_waits_three_times_at_most() {
    let world = waits_for_fleet(vec![verification(); 4]);
    let tip = world.git.tip_now();
    fleet_answers(&world, move |_| BaselineResolution::Moved {
        tip: tip.clone(),
    });

    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        refused.text.contains("--hold-until Tverify"),
        "{}",
        refused.text
    );
    assert_eq!(waited_s(&world), 15);
}

/// `unit:c` fails only with the change, so no answer about `unit:both` could land it.
#[test]
fn a_gate_with_any_other_failure_is_refused_without_a_wait() {
    let world = waits_for_fleet(vec![verification()]);
    let own = ("unit:c", "c.txt", "bad");
    world.gate.broken_by.lock().unwrap().push(own);
    let changes = [("a.txt", "mine"), ("c.txt", "bad")];
    world.hold("tree-01", "t.1", "local_a", &changes);
    fleet_answers(&world, |_| panic!("the landing waited"));

    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(refused.text.contains("fix unit:c"), "{}", refused.text);
    assert_eq!(waited_s(&world), 0);
}

#[test]
fn a_stop_or_an_emergency_ends_the_wait() {
    let stopped = waits_for_fleet(vec![verification()]);
    fleet_answers(&stopped, |_| {
        let activity = steps::current().expect("the landing's activity");
        activity.request_stop().unwrap();
        verification()
    });
    let (_, reply) = in_activity(|| stopped.land_as("tree-01", "local_a"));
    assert!(reply.text.contains("stopped"), "{}", reply.text);
    assert_eq!(waited_s(&stopped), 5);

    let frozen = waits_for_fleet(vec![verification()]);
    let hub = frozen.hub.clone();
    fleet_answers(&frozen, move |asked| {
        if asked == 0 {
            declare(hub.as_ref(), None);
        }
        verification()
    });
    let reply = frozen.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::Paused, "{}", reply.text);
    assert_eq!(waited_s(&frozen), 60);
    assert!(frozen.git.pushes().is_empty());
}

#[test]
fn a_cloud_landing_keeps_candidate_only_failures_in_the_gate() {
    let world = broken("a.txt", "broken");
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "broken")]);
    *world.hub.cloud_baselines.lock().unwrap() = Some(VecDeque::new());

    let failed = world.land_as("tree-01", "local_a");
    assert_eq!(failed.exit, Exit::CheckFailed, "{}", failed.text);
    assert!(
        failed.text.contains("the failure is this change's"),
        "{}",
        failed.text
    );
    assert!(world.hub.baseline_reports.lock().unwrap().is_empty());
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_cloud_landing_sends_a_failure_the_fleet_passes_at_the_tip_to_the_fleet() {
    let world = broken("b.txt", "broken");
    world.git.land_other(&[("b.txt", "broken")]);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    *world.hub.cloud_baselines.lock().unwrap() = Some([BaselineResolution::Passed].into());

    let refused = world.land_as("tree-01", "local_a");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        !refused.text.contains("the failure is this change's"),
        "{}",
        refused.text
    );
    assert!(
        refused.text.contains("unit:both fails at staging")
            && refused.text.contains("in this container too"),
        "{}",
        refused.text
    );
    assert!(
        refused
            .text
            .contains("next     ignite release --needs fleet -m \"<note>\""),
        "{}",
        refused.text
    );
    assert_eq!(world.hub.baseline_reports.lock().unwrap().len(), 1);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_late_fleet_pass_only_explains_a_failure_with_the_same_inputs() {
    for file in ["c.txt", "b.txt"] {
        let world = waits_for_fleet(vec![verification()]);
        let (git, hub) = (world.git.clone(), world.hub.clone());
        fleet_answers(&world, move |asked| {
            assert_eq!(asked, 0);
            assert_eq!(hub.holder("staging"), None);
            git.land_other(&[(file, "fixed")]);
            BaselineResolution::Passed
        });
        let reply = world.land_as("tree-01", "local_a");
        if file == "c.txt" {
            assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
            assert!(reply.text.contains("--needs fleet"));
            assert!(world.git.pushes().is_empty());
        } else {
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert_eq!(world.git.pushes().len(), 1);
        }
        assert_eq!(world.hub.baseline_reports.lock().unwrap().len(), 1);
    }
}

#[test]
fn a_retry_after_verification_checks_the_fixed_base_and_blocks_a_new_failure() {
    let world = waits_for_fleet(vec![verification()]);
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    let first = super::resumed::run(&world, "L-1");
    assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
    assert!(
        first.text.contains("1800 s for fleet verification"),
        "{}",
        first.text
    );

    world.clock.advance(600.0);
    world.git.land_other(&[("b.txt", "fixed")]);
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", "a.txt", "mine"));
    let retry = super::resumed::run(&world, "L-2");
    assert_eq!(retry.exit, Exit::CheckFailed, "{}", retry.text);
    assert!(retry.text.contains("unit:both passes at"), "{}", retry.text);
    let landing = &retry.json.unwrap()["landing"];
    assert_eq!(landing["retry"]["gap_s"], 600.0);
    assert_eq!(landing["verification_waits"], serde_json::json!([]));
    assert_eq!(world.gate.checks_runs.lock().unwrap().len(), 2);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_second_failing_input_requires_a_new_fleet_answer() {
    let world = waits_for_fleet(vec![verification(), verification()]);
    world
        .gate
        .broken_by
        .lock()
        .unwrap()
        .push(("unit:both", "b.txt", "still broken"));
    let git = world.git.clone();
    fleet_answers(&world, move |asked| {
        if asked == 0 {
            git.land_other(&[("b.txt", "still broken")]);
            BaselineResolution::Moved { tip: git.tip_now() }
        } else {
            assert_eq!(asked, 1);
            BaselineResolution::Passed
        }
    });
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert_ne!(reports[0].key.hash, reports[1].key.hash);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_landing_stops_polling_the_answered_check_while_another_is_pending() {
    let world = waits_for_fleet(vec![verification(), verification()]);
    world.git.land_other(&[("c.txt", "broken")]);
    world.gate.broken_by.lock().unwrap().extend([
        ("unit:c", "c.txt", "broken"),
        ("unit:c", "c.txt", "still broken"),
    ]);
    world.hold(
        "tree-01",
        "t.1",
        "local_a",
        &[("a.txt", "mine"), ("c.txt", "still broken")],
    );
    let git = world.git.clone();
    fleet_answers(&world, move |asked| match asked {
        0 => {
            git.land_other(&[("unrelated.txt", "other")]);
            BaselineResolution::Moved { tip: git.tip_now() }
        }
        1 => verification(),
        2 => BaselineResolution::Passed,
        _ => panic!("polled an answered check"),
    });
    let reply = world.land_as("tree-01", "local_a");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert!(
        reply.text.contains("has since passed unit:c"),
        "{}",
        reply.text
    );
    assert_eq!(waited_s(&world), 10);
    assert!(world.git.pushes().is_empty());
}

/// A landing on a machine of kind `place` compared `unit:both` at `commit`.
fn compared_by(world: &World, place: Place, commit: &Commit, outcome: Outcome) {
    let check: ignite_core::ids::CheckName = "unit:both".parse().unwrap();
    let failed_key = (outcome == Outcome::Fail).then(|| ResultKey {
        check: check.clone(),
        hash: "f".repeat(64).parse().unwrap(),
        platform: None,
    });
    let verdict = ComparedCheck {
        express: None,
        check: check.clone(),
        outcome,
        failed_key,
        platform: None,
        inputs: vec!["b.txt".to_owned()],
        output: String::new(),
    };
    let checks = vec![check];
    let begin = ComparisonStep::Begin {
        commit: commit.clone(),
        checks: checks.clone(),
    };
    let end = ComparisonStep::End {
        commit: commit.clone(),
        checks,
        verdicts: vec![verdict],
    };
    let mut db = world.hub.comparison_db.lock().unwrap();
    for step in [begin, end] {
        let request = ComparisonRequest {
            ticket: "t.8".parse().unwrap(),
            os: Os::current().unwrap(),
            step,
        };
        let now = world.clock.now();
        staging_comparisons::answer(db.as_mut().unwrap(), place, &request, now).unwrap();
    }
}

/// `unit:both` fails on `staging` under the open regression of `Trepair`, whose first landing did
/// not fix it. A landing on a machine of kind `place` then saw it fail, and `later` landed after
/// that. `Trepair` landed `later` too when `repairs_again`. Returns the last commit as well.
fn repaired_in_vain(place: Place, repairs_again: bool) -> (World, Commit) {
    let world = waits_for_fleet(vec![verification()]);
    let first_bad = world.git.tip_now();
    world.git.land_other(&[("repair.txt", "no help")]);
    let repair = world.git.tip_now();
    world.git.land_other(&[("c.txt", "between")]);
    let seen = world.git.tip_now();
    world.git.land_other(&[("c.txt", "later")]);
    let later = world.git.tip_now();
    let mut landed = vec![repair.as_str()];
    if repairs_again {
        landed.push(later.as_str());
    }
    let conn = ignite_store::hub::open_in_memory().unwrap();
    conn.execute(
        "INSERT INTO tickets (id, title, status, created_at, created_by, updated_at, version,
                              landed)
         VALUES ('Trepair', 'Regression', 'open', 'x', 't', 'x', 0, ?1)",
        [serde_json::json!({ "commits": landed }).to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('unit:both', 'Trepair', ?1, ?1, 'reopened')",
        [first_bad.as_str()],
    )
    .unwrap();
    *world.hub.comparison_db.lock().unwrap() = Some(conn);
    compared_by(&world, place, &seen, Outcome::Fail);
    world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
    (world, later)
}

/// Every landing used to wait for the fleet to verify such a failure again, because the
/// regression's first failure is older than the repair that did not work.
#[test]
fn a_failure_the_fleet_saw_after_a_repair_excuses_a_cloud_landing() {
    let (world, _) = repaired_in_vain(Place::Fleet, false);

    let reply = world.land_as("tree-01", "local_a");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert!(reply.text.contains("(Trepair)"), "{}", reply.text);
    assert!(world.gate.checks_runs.lock().unwrap().is_empty());
    assert!(world.hub.baseline_reports.lock().unwrap().is_empty());
}

#[test]
fn a_failure_after_a_repair_excuses_nothing_once_it_may_be_fixed_or_without_the_fleet() {
    for ended in ["pass", "repair", "own file", "container"] {
        let place = if ended == "container" {
            Place::Cloud
        } else {
            Place::Fleet
        };
        let (world, later) = repaired_in_vain(place, ended == "repair");
        match ended {
            "pass" => compared_by(&world, Place::Fleet, &later, Outcome::Pass),
            "own file" => world.gate.edited.lock().unwrap().push("unit:both"),
            _ => {}
        }

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::CheckFailed, "{ended}: {}", reply.text);
        assert!(reply.text.contains("Tverify"), "{ended}: {}", reply.text);
        assert!(world.git.pushes().is_empty(), "{ended}");
        let reports = world.hub.baseline_reports.lock().unwrap();
        assert_eq!(reports.len(), 1, "{ended}");
    }
}

/// The same package fails on both inputs. Only the candidate with a second
/// diagnostic must be refused before the fleet can excuse the first one.
#[test]
fn a_package_baseline_covers_only_the_same_diagnostics() {
    for extra in [true, false] {
        let world = waits_for_fleet(vec![BaselineResolution::Repair {
            ticket: "Trepair".parse().unwrap(),
        }]);
        world.gate.package_families.lock().unwrap().push("unit");
        if extra {
            world
                .gate
                .broken_by
                .lock()
                .unwrap()
                .push(("unit:both", "a.txt", "mine"));
        }
        let reply = world.land_as("tree-01", "local_a");
        let reports = world.hub.baseline_reports.lock().unwrap();
        if extra {
            assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
            assert!(world.git.pushes().is_empty());
            assert!(reports.is_empty());
        } else {
            assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
            assert!(reply.text.contains("unit:both (Trepair)"), "{}", reply.text);
            assert_eq!(reports.len(), 1);
            assert_ne!(reports[0].key.hash, reports[0].candidate_hash);
        }
    }
}
