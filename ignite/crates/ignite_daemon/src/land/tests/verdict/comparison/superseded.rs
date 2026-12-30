//! A cloud landing's older comparison whose failure the fleet has seen on the same inputs, without
//! a request to verify it. The hub files no repair for such a failure at an older commit. Until
//! December 29, 2026 the landings were not told of it, so each reported that comparison again, and
//! three landings of one finished change were refused with the same answer.

use super::*;

const SAID: &str = "a newer fleet run superseded the failure";

/// A tip round on the fleet fails `unit:both` at `commit` on the same inputs as the comparison
/// that is stored for that commit.
fn failed_in_tip_round(world: &World, commit: &Commit) {
    let db = world.hub.comparison_db.lock().unwrap();
    let conn = db.as_ref().unwrap();
    let now = world.clock.now().to_string();
    conn.execute(
        "INSERT INTO records (machine, verb, class, family, queued_s, wall_s, cpu_s, peak_mb,
                              commit_sha, ignite, at)
         VALUES ('m-9', 'tip', 'tip', 'unit', 0, 0, 0, 0, ?1, 'x', ?2)",
        [commit.as_str(), &now],
    )
    .unwrap();
    let stored = conn
        .execute(
            "INSERT INTO results (check_name, hash, outcome, machine, record, at, last_lookup)
             SELECT 'unit:both', verdict ->> '$.failed_key.hash', 'fail', 'm-9',
                    last_insert_rowid(), ?2, ?2
             FROM staging_comparisons WHERE commit_sha = ?1",
            [commit.as_str(), &now],
        )
        .unwrap();
    assert_eq!(stored, 1);
}

/// Another container's comparison failed at `bad`, `staging` moved on, and the hub answers the
/// landings' reports with `answers`. The fake hub takes a comparison for a container's only once
/// it has answers to give.
fn seen_before(world: &World, bad: &Commit, change: (&str, &str), answers: &[BaselineResolution]) {
    *world.hub.cloud_baselines.lock().unwrap() = Some(answers.to_vec().into());
    compared(world, bad, Outcome::Fail, &["b.txt", "lib"]);
    world.git.land_other(&[change]);
    world.hub.verifies_superseded.store(true, Ordering::SeqCst);
}

fn moved(world: &World) -> BaselineResolution {
    BaselineResolution::Moved {
        tip: world.git.tip_now(),
    }
}

/// The fleet's result reaches the hub while the first landing reports the old failure. The second
/// landing runs the check at the tip, where the failure is real, and gets the ticket of its repair.
#[test]
fn the_landing_after_a_superseded_report_compares_at_the_tip_and_gets_an_owner() {
    let (world, bad) = broken_on_staging();
    let change = ("lib/deep/b.txt", "later");
    seen_before(&world, &bad, change, &[]);
    let tip = world.git.tip_now();
    let repair = BaselineResolution::Repair {
        ticket: "Trepair".parse().unwrap(),
    };
    *world.hub.cloud_baselines.lock().unwrap() = Some([moved(&world), repair].into());

    let refused = land(&world, "mine");
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(refused.text.contains(SAID), "{}", refused.text);
    assert_eq!(runs(&world), 0);

    failed_in_tip_round(&world, &bad);
    let landed = world.land_as("tree-01", "local_a");

    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    assert!(landed.text.contains("Trepair"), "{}", landed.text);
    assert_eq!(runs(&world), 1);
    let reports = world.hub.baseline_reports.lock().unwrap();
    let sent: Vec<_> = (reports.iter())
        .map(|report| (&report.baseline, report.superseded))
        .collect();
    assert_eq!(sent, [(&bad, true), (&tip, false)]);
}

/// `staging` was repaired since the old failure, and the landing's own change breaks the check.
/// The run at the tip shows that, where the old failure would have hidden it.
#[test]
fn a_superseded_failure_does_not_hide_one_that_only_the_change_causes() {
    let (world, bad) = broken_on_staging();
    let own = ("unit:both", "a.txt", "bad");
    world.gate.broken_by.lock().unwrap().push(own);
    seen_before(&world, &bad, ("b.txt", "repaired"), &[]);
    *world.hub.cloud_baselines.lock().unwrap() = Some([moved(&world)].into());

    let refused = land(&world, "bad");
    assert!(refused.text.contains(SAID), "{}", refused.text);

    failed_in_tip_round(&world, &bad);
    let refused = world.land_as("tree-01", "local_a");

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    let fault = "so the failure is this change's";
    assert!(refused.text.contains(fault), "{}", refused.text);
    assert_eq!(runs(&world), 1);
    assert_eq!(world.hub.baseline_reports.lock().unwrap().len(), 1);
}

/// A still older failure on inputs that the fleet never ran does not take the place of the one
/// that the fleet has seen.
#[test]
fn an_older_failure_does_not_answer_for_a_superseded_one() {
    let (world, first) = broken_on_staging();
    *world.hub.cloud_baselines.lock().unwrap() = Some([].into());
    compared(&world, &first, Outcome::Fail, &["b.txt", "lib"]);
    world.git.land_other(&[("a.txt", "other")]);
    let second = world.git.tip_now();
    let repair = BaselineResolution::Repair {
        ticket: "Trepair".parse().unwrap(),
    };
    seen_before(&world, &second, ("lib/deep/b.txt", "later"), &[repair]);
    failed_in_tip_round(&world, &second);
    let tip = world.git.tip_now();

    world.hold("tree-01", "t.1", "local_a", &[("c.txt", "mine")]);
    world.land_as("tree-01", "local_a");

    let reports = world.hub.baseline_reports.lock().unwrap();
    assert!(reports.iter().all(|report| report.baseline == tip));
    assert_eq!(runs(&world), 1);
}
