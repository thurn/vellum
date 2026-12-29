//! What a landing by verdict learns from the hub before it builds `staging` to compare a failing
//! check: an open regression, or the comparison another landing makes.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use ignite_core::config::Os;
use ignite_core::ids::Commit;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{
    BaselineResolution, ComparedCheck, ComparisonRequest, ComparisonStep, StagingPass,
};
use ignite_core::traits::{Clock, Hub};

use super::super::World;
use super::broken_b;
use crate::land::Landing;
use crate::land::env::LandTrees;
use crate::land::evidence::PassedBefore;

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
    open_regression_in(&world.hub, bad, repairs);
}

fn open_regression_in(hub: &super::super::fakes::LeaseHub, bad: &Commit, repairs: &[&Commit]) {
    let db = hub.comparison_db.lock().unwrap();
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

/// Stores a verdict of `unit:both` that another landing reached at `commit`, by the inputs
/// `inputs`.
fn compared(world: &World, commit: &Commit, outcome: Outcome, inputs: &[&str]) {
    record_compared(&world.hub, &world.git, &world.ctx, commit, outcome, inputs);
}

fn record_compared(
    hub: &super::super::fakes::LeaseHub,
    git: &super::super::fakes::TestGit,
    ctx: &crate::server::Context,
    commit: &Commit,
    outcome: Outcome,
    inputs: &[&str],
) {
    let check: ignite_core::ids::CheckName = "unit:both".parse().unwrap();
    git.check_out(Path::new("/other"), commit);
    let key = super::super::fakes::key(ctx, Path::new("/other"), "unit:both", &["a.txt", "b.txt"]);
    let ask = |step| ComparisonRequest {
        ticket: "t.2".parse().unwrap(),
        os: Os::current().unwrap(),
        step,
    };
    let checks = vec![check.clone()];
    let begin = ComparisonStep::Begin {
        commit: commit.clone(),
        checks: checks.clone(),
    };
    hub.comparisons(&ask(begin)).unwrap();
    let verdict = ComparedCheck {
        check,
        outcome,
        failed_key: (outcome == Outcome::Fail).then_some(key),
        platform: None,
        inputs: inputs.iter().map(|input| (*input).to_owned()).collect(),
        output: "said".to_owned(),
    };
    let end = ComparisonStep::End {
        commit: commit.clone(),
        checks,
        verdicts: vec![verdict],
    };
    hub.comparisons(&ask(end)).unwrap();
}

/// Most of a check's inputs are directories. A pass from before a file inside one changed says
/// nothing certain about the newer commit. Compare it once, even across two attempts.
#[test]
fn a_pass_from_before_a_change_inside_an_input_directory_is_not_a_verdict() {
    for (changed, runs_here) in [("lib/deep/b.txt", 1), ("library/b.txt", 0)] {
        let world = own_fault();
        compared(&world, &world.git.tip_now(), Outcome::Pass, &["lib"]);
        world.git.land_other(&[(changed, "later")]);

        for _ in 0..2 {
            let reply = land(&world, "bad");
            assert_eq!(reply.exit, Exit::CheckFailed, "{changed}: {}", reply.text);
        }

        assert_eq!(runs(&world), runs_here, "{changed}");
    }
}

/// A failure answers for later commits although the check's inputs changed, because a check with
/// broad inputs has a new one at nearly every commit. The report names the commit where the
/// failure was seen, which its input hash belongs to.
#[test]
fn a_failure_seen_on_staging_answers_a_landing_at_a_later_commit() {
    let (world, bad) = broken_on_staging();
    world.git.land_other(&[("lib/deep/b.txt", "later")]);
    let answer = BaselineResolution::Verification {
        ticket: "Tverify".parse().unwrap(),
    };
    *world.hub.cloud_baselines.lock().unwrap() = Some([answer].into());
    compared(&world, &bad, Outcome::Fail, &["b.txt", "lib"]);
    world.hub.verifies_superseded.store(true, Ordering::SeqCst);

    let reply = land(&world, "mine");

    assert!(reply.text.contains("Tverify"), "{}", reply.text);
    assert_eq!(runs(&world), 0);
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports[0].baseline, bad);
    assert!(reports[0].superseded);
}

/// A commit that changes the check's own file, a landing of the ticket that owned the failure,
/// and a pass there each may mean that the check works again.
#[test]
fn a_failure_seen_on_staging_stops_answering_once_something_may_have_fixed_it() {
    for fix in ["own file", "owner", "pass"] {
        let (world, bad) = broken_on_staging();
        compared(&world, &bad, Outcome::Fail, &["b.txt", "lib"]);
        world.git.land_other(&[("lib/deep/b.txt", "later")]);
        let later = world.git.tip_now();
        match fix {
            "own file" => world.gate.edited.lock().unwrap().push("unit:both"),
            "owner" => {
                open_regression(&world, &bad, &[&later]);
                let db = world.hub.comparison_db.lock().unwrap();
                let closed = "UPDATE tickets SET status = 'closed'";
                db.as_ref().unwrap().execute(closed, []).unwrap();
            }
            _ => passed_in_tip_round(&world, &later),
        }

        let reply = land(&world, "mine");

        // The scripted gate takes the landing's own change for one of the check's file as well.
        if fix != "own file" {
            assert_eq!(reply.exit, Exit::Success, "{fix}: {}", reply.text);
        }
        assert_eq!(runs(&world), 1, "{fix}");
    }
}

/// A fleet machine ran `unit:both` at `commit` under a verification request, on inputs that hash
/// to `digit` repeated.
fn verified_by_fleet(world: &World, commit: &Commit, digit: &str, outcome: &str) {
    let db = world.hub.comparison_db.lock().unwrap();
    let conn = db.as_ref().unwrap();
    let now = world.clock.now().to_string();
    conn.execute(
        "INSERT OR IGNORE INTO tickets (id, title, status, created_at, created_by, updated_at,
                                        version, metadata)
         VALUES ('Tverify', 'Verify', 'closed', 'x', 'ignite-upkeep', 'x', 0,
                 '{\"baseline_verification\": {}}')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO records (machine, ticket, verb, class, family, queued_s, wall_s, cpu_s,
                              peak_mb, commit_sha, ignite, at)
         VALUES ('m-9', 'Tverify', 'test', 'agent', 'unit', 0, 0, 0, 0, ?1, 'x', ?2)",
        [commit.as_str(), &now],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO results (check_name, hash, outcome, machine, record, at, last_lookup)
         VALUES ('unit:both', ?1, ?2, 'm-9', last_insert_rowid(), ?3, ?3)",
        [&digit.repeat(64), outcome, &now],
    )
    .unwrap();
}

/// The fleet verified an old container failure on newer inputs, so the hub can no longer use it.
/// The first landing runs the check once at the tip and reports that failure, the second uses
/// the same verdict, and a tip with other inputs that the fleet has run is compared again.
#[test]
fn a_failure_superseded_by_a_fleet_run_is_compared_once_at_the_tip() {
    for outcome in ["pass", "fail"] {
        let (world, bad) = broken_on_staging();
        compared(&world, &bad, Outcome::Fail, &["b.txt", "lib"]);
        world.git.land_other(&[("lib/deep/b.txt", "later")]);
        let tip = world.git.tip_now();
        verified_by_fleet(&world, &tip, "c", outcome);
        let answer = || BaselineResolution::Verification {
            ticket: "Tagain".parse().unwrap(),
        };
        let answers = [answer(), answer(), answer()];
        *world.hub.cloud_baselines.lock().unwrap() = Some(answers.into());
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
        world.hold("tree-02", "t.2", "local_b", &[("a.txt", "yours")]);

        for (tree, session) in [("tree-01", "local_a"), ("tree-02", "local_b")] {
            let reply = world.land_as(tree, session);
            assert!(reply.text.contains("Tagain"), "{outcome}: {}", reply.text);
            assert_eq!(runs(&world), 1, "{outcome}");
        }
        world.git.land_other(&[("b.txt", "broken again")]);
        let moved = world.git.tip_now();
        verified_by_fleet(&world, &moved, "d", outcome);
        world
            .gate
            .broken_by
            .lock()
            .unwrap()
            .push(("unit:both", "b.txt", "broken again"));
        land(&world, "mine");

        assert_eq!(runs(&world), 2, "{outcome}");
        let reports = world.hub.baseline_reports.lock().unwrap();
        let seen: Vec<_> = reports
            .iter()
            .map(|r| (&r.baseline, r.superseded))
            .collect();
        assert_eq!(
            seen,
            [(&tip, false), (&tip, false), (&moved, false)],
            "{outcome}"
        );
        assert!(world.hub.hub.regressions().is_empty());
    }
}

/// The fleet's run can reach the hub between the landing's question and its report. The landing
/// then promises no repair, since that run may have passed.
#[test]
fn a_report_superseded_since_the_question_promises_no_repair() {
    let (world, bad) = broken_on_staging();
    world.git.land_other(&[("lib/deep/b.txt", "later")]);
    let answer = BaselineResolution::Moved {
        tip: world.git.tip_now(),
    };
    *world.hub.cloud_baselines.lock().unwrap() = Some([answer].into());
    compared(&world, &bad, Outcome::Fail, &["b.txt", "lib"]);
    world.hub.verifies_superseded.store(true, Ordering::SeqCst);

    let reply = land(&world, "mine");

    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    let said = "a newer fleet run superseded the failure";
    assert!(reply.text.contains(said), "{}", reply.text);
    assert!(!reply.text.contains("being filed"), "{}", reply.text);
}

/// A world with a hub that shares comparisons, in which the change `a.txt` = "bad" breaks
/// `unit:both`, which passes on `staging`.
fn own_fault() -> World {
    let world = broken_b();
    *world.hub.comparison_db.lock().unwrap() = Some(ignite_store::hub::open_in_memory().unwrap());
    let broken = ("unit:both", "a.txt", "bad");
    world.gate.broken_by.lock().unwrap().push(broken);
    world
}

#[test]
fn a_retry_uses_its_verified_comparison_without_waiting_at_an_equivalent_base() {
    let world = own_fault();
    let first = land(&world, "bad");
    assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
    assert_eq!(runs(&world), 1);

    world.git.land_other(&[("c.txt", "unrelated")]);
    let other = ComparisonRequest {
        ticket: "t.2".parse().unwrap(),
        os: Os::current().unwrap(),
        step: ComparisonStep::Begin {
            commit: world.git.tip_now(),
            checks: vec!["unit:both".parse().unwrap()],
        },
    };
    assert_eq!(world.hub.comparisons(&other).unwrap().checks.len(), 1);

    let retry = land(&world, "bad");

    assert_eq!(retry.exit, Exit::CheckFailed, "{}", retry.text);
    assert!(
        retry.text.contains("the failure is this change's"),
        "{}",
        retry.text
    );
    assert_eq!(runs(&world), 1);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_retry_attributes_a_saved_baseline_failure_at_the_new_base() {
    let (world, old) = broken_on_staging();
    *world.hub.cloud_baselines.lock().unwrap() = Some(
        ["Tfirst", "Tsecond"]
            .map(|name| BaselineResolution::Verification {
                ticket: name.parse().unwrap(),
            })
            .into(),
    );
    let first = land(&world, "mine");
    assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
    assert!(first.text.contains("Tfirst"), "{}", first.text);

    world.git.land_other(&[("c.txt", "unrelated")]);
    let new = world.git.tip_now();
    let retry = land(&world, "mine");

    assert_eq!(retry.exit, Exit::CheckFailed, "{}", retry.text);
    assert!(retry.text.contains("Tsecond"), "{}", retry.text);
    assert_eq!(runs(&world), 1);
    let reports = world.hub.baseline_reports.lock().unwrap();
    assert_eq!(reports.len(), 2);
    assert_eq!(reports[0].baseline, old);
    assert_eq!(reports[1].baseline, new);
    assert_eq!(reports[0].key, reports[1].key);
    assert!(reports.iter().all(|report| !report.superseded));
}

#[test]
fn a_retry_compares_again_if_the_baseline_dependencies_might_have_changed() {
    for (changed, proven) in [("b.txt", true), ("rules.toml", true), ("c.txt", false)] {
        let world = own_fault();
        world
            .gate
            .rekeyed_by
            .lock()
            .unwrap()
            .push(("unit:both", "rules.toml"));
        if !proven {
            world.gate.unproven_inputs.lock().unwrap().push("unit:both");
        }
        // Keep the candidate key identical even when staging changes b.txt.
        let patch = [("a.txt", "bad"), ("b.txt", "patched")];
        world.hold("tree-01", "t.1", "local_a", &patch);
        let first = world.land_as("tree-01", "local_a");
        assert_eq!(first.exit, Exit::CheckFailed, "{changed}: {}", first.text);
        assert_eq!(runs(&world), 1, "{changed}");

        world.git.land_other(&[(changed, "new")]);
        world.hold("tree-01", "t.1", "local_a", &patch);
        let retry = world.land_as("tree-01", "local_a");

        assert_eq!(retry.exit, Exit::CheckFailed, "{changed}: {}", retry.text);
        assert!(
            retry.text.contains("the failure is this change's"),
            "{changed}: {}",
            retry.text
        );
        assert_eq!(runs(&world), 2, "{changed}");
    }
}

/// The hub holds a pass of `unit:both` from a tip round at `commit`, made now.
fn passed_in_tip_round(world: &World, commit: &Commit) {
    let db = world.hub.comparison_db.lock().unwrap();
    let conn = db.as_ref().unwrap();
    let now = world.clock.now().to_string();
    conn.execute(
        "INSERT INTO records (id, machine, verb, class, queued_s, wall_s, cpu_s, peak_mb,
                              commit_sha, ignite, at)
         VALUES (1, 'm-9', 'tip', 'tip', 0, 0, 0, 0, ?1, 'x', ?2)",
        [commit.as_str(), &now],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO results (check_name, hash, outcome, machine, record, at, last_lookup)
         VALUES ('unit:both', 'h', 'pass', 'm-9', 1, ?1, ?1)",
        [&now],
    )
    .unwrap();
}

/// The first landing is refused from what the hub knows, and says so. If it was blamed wrongly,
/// landing again as it is runs the check on `staging`.
#[test]
fn a_check_known_to_pass_on_staging_refuses_one_landing_without_building_it() {
    let world = own_fault();
    let passed = world.git.tip_now();
    passed_in_tip_round(&world, &passed);

    let first = land(&world, "bad");

    assert_eq!(first.exit, Exit::CheckFailed, "{}", first.text);
    for said in [
        "unit:both passed on staging at ",
        "Pacific",
        "staging was not built",
        "that landing runs the check on staging",
    ] {
        assert!(first.text.contains(said), "{said}: {}", first.text);
    }
    assert_eq!(runs(&world), 0);

    let second = world.land_as("tree-01", "local_a");

    assert_eq!(second.exit, Exit::CheckFailed, "{}", second.text);
    let said = "unit:both passes at";
    assert!(second.text.contains(said), "{}", second.text);
    assert_eq!(runs(&world), 1);
    assert!(world.git.pushes().is_empty());
}

#[test]
fn a_refusal_names_the_commit_where_the_check_passed_and_when() {
    let before = PassedBefore {
        check: "unit:both".parse().unwrap(),
        pass: StagingPass {
            commit: "0c40dae6".repeat(5).parse().unwrap(),
            at: "2026-12-24T20:55:00.000Z".parse().unwrap(),
            gated_base: None,
        },
    };
    let place = "at 0c40dae (Thu Dec 24 12:55 PM Pacific)";
    assert_eq!(before.place(), place);
}

/// A pass before the commit that broke the check cannot blame the change.
#[test]
fn a_stale_pass_does_not_force_a_second_landing() {
    let (world, bad) = broken_on_staging();
    let before = world.git.parent_of(&bad).unwrap();
    passed_in_tip_round(&world, &before);

    let reply = land(&world, "mine");

    assert_eq!(reply.exit, Exit::Success, "{}", reply.text);
    assert_eq!(runs(&world), 1);
}

/// The gate passed the check on its base, so the failure on the replay came with the commits
/// landed since. A pass from before them cannot say whether they or the change broke it.
#[test]
fn a_failure_on_the_replay_is_compared_unless_the_check_passed_after_the_gates_base() {
    for newer in [false, true] {
        let mut world = own_fault();
        world.ctx.config.land.recheck_on_overlap = vec!["unit:both".parse().unwrap()];
        world.gate.broken_by.lock().unwrap().clear();
        let broken = ("unit:both", "c.txt", "bad");
        world.gate.broken_by.lock().unwrap().push(broken);
        let base = world.git.tip_now();
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
        world.git.land_other(&[("a.txt", "theirs")]);
        let tip = world.git.tip_now();
        passed_in_tip_round(&world, if newer { &tip } else { &base });
        let merged = super::super::fakes::edits(&[("a.txt", "both"), ("c.txt", "bad")]);
        let mut repo = world.git.repo.lock().unwrap();
        repo.replay_merges.push_back(merged);
        drop(repo);

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
        // The replay is one run, and `staging` the other.
        assert_eq!(runs(&world), if newer { 1 } else { 2 }, "{}", reply.text);
        let said = reply.text.contains("which was not built again");
        assert_eq!(said, newer, "{}", reply.text);
    }
}

/// `staging` moves while the first pass compares a build family's failure there. The next pass uses
/// that comparison when none of the check's inputs changed, and otherwise runs the check again.
#[test]
fn a_comparison_answers_the_landings_next_pass_until_an_input_changes() {
    for (landed, on_staging) in [("c.txt", 1), ("b.txt", 2)] {
        let mut world = broken_b();
        *world.hub.comparison_db.lock().unwrap() =
            Some(ignite_store::hub::open_in_memory().unwrap());
        world.ctx.config.land.recheck_builds = true;
        world.gate.builds.lock().unwrap().push("unit");
        let still = ("unit:both", "b.txt", "still broken");
        world.gate.broken_by.lock().unwrap().push(still);
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "mine")]);
        super::store_verdict(&world, &super::base_of(&world));
        world.git.land_other(&[("b.txt", "broken")]);
        let (git, count) = (world.git.clone(), AtomicU32::new(0));
        world.gate.during_recheck(move || {
            if count.fetch_add(1, Ordering::SeqCst) == 1 {
                git.land_other(&[(landed, "still broken")]);
            }
        });

        let reply = world.land_as("tree-01", "local_a");

        assert_eq!(reply.exit, Exit::Success, "{landed}: {}", reply.text);
        assert_eq!(reply.json.unwrap()["passes"], 2, "{landed}");
        let ran = world.gate.checks_runs.lock().unwrap();
        let ran = ran.iter().filter(|(_, checks)| !checks.is_empty()).count();
        // The first pass's replay is the other run.
        assert_eq!(ran, 1 + on_staging, "{landed}");
        assert_eq!(world.hub.hub.regressions().len(), 1, "{landed}");
        assert_eq!(world.git.pushes().len(), 1);
    }
}

/// Two landings compare the check at different commits of `staging`, in different trees. The
/// first tree has built its landing's change since its comparison. The second comparison runs
/// the check itself, and builds the programs only when their inputs changed.
#[test]
fn a_comparison_runs_the_programs_that_one_in_another_tree_built_from_the_same_inputs() {
    use crate::build::tests::programs_tests::{paired_program_trees, write_tool};
    use crate::steps::{Kind, Steps, Work};
    use ignite_core::protocol::Class;
    use ignite_core::traits::Builds;

    for (second_input, builds) in [('3', 2), ('5', 3)] {
        let world = own_fault();
        let (f, first, first_path, second, second_path) = paired_program_trees(true);
        let f = Arc::new(f);
        write_tool(&first_path, "base");
        write_tool(&second_path, "base");
        let steps = Arc::new(Steps::new(Arc::new(ignite_core::time::SystemClock)));
        let build = {
            let f = f.clone();
            move |tree: &ignite_core::ids::TreeId, input| {
                let work = Work {
                    class: Some(Class::Land),
                    ..Work::default()
                };
                let landing = steps.begin(Kind::Verb("land".to_owned()), work);
                let _entered = landing.enter();
                f.set_program_input(input);
                f.manager.ensure(tree, "programs", &[]);
                assert!(f.manager.current(tree, "programs", &[]));
            }
        };
        world.hold("tree-01", "t.1", "local_a", &[("a.txt", "bad")]);
        world.gate.during_recheck({
            let (build, first) = (build.clone(), first.clone());
            move || build(&first, '3')
        });
        let refused = world.land_as("tree-01", "local_a");
        build(&first, '4');
        assert_eq!(f.launched_builds(), 2);

        world.git.land_other(&[("b.txt", "broken")]);
        world.hold("tree-02", "t.2", "local_b", &[("a.txt", "mine")]);
        world
            .gate
            .during_recheck(move || build(&second, second_input));
        let landed = world.land_as("tree-02", "local_b");

        assert_eq!(f.launched_builds(), builds);
        assert_eq!(runs(&world), 2);
        assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
        assert!(
            refused.text.contains("unit:both passes at"),
            "{}",
            refused.text
        );
        assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
        assert_eq!(world.hub.hub.regressions().len(), 1);
    }
}

/// Occupies every landing tree, runs `during_wait` on the first tree-wait pause, then frees them.
fn pause_while_trees_busy(
    world: &mut World,
    tip: &Commit,
    during_wait: impl Fn() + Send + Sync + 'static,
) -> usize {
    let mut busy = Vec::new();
    while let Some(tree) = world
        .trees
        .lease_landing(&format!("other {}", busy.len()), tip)
        .unwrap()
    {
        busy.push(tree);
    }
    let leased_before = world.trees.leased.lock().unwrap().len();
    let (trees, clock, tip) = (world.trees.clone(), world.clock.clone(), tip.clone());
    let freed = std::sync::Mutex::new(busy);
    world.landing = Arc::new(Landing {
        trees: world.trees.clone(),
        gate: world.gate.clone(),
        records: world.landing.records.clone(),
        express: None,
        format: None,
        pause: Arc::new(move |seconds| {
            assert!(trees.replay_waits());
            clock.advance(seconds);
            during_wait();
            for tree in freed.lock().unwrap().drain(..) {
                trees.release_landing(&tree.tree, Some(&tip)).unwrap();
            }
        }),
        emergency_db: None,
    });
    leased_before
}

#[test]
fn a_queued_comparison_resolved_while_waiting_skips_its_replay_and_leaves_the_tree_free() {
    for same_base in [true, false] {
        let (mut world, bad) = broken_on_staging();
        if !same_base {
            world.git.land_other(&[("c.txt", "unrelated")]);
        }
        let tip = world.git.tip_now();
        let (hub, git, ctx, at) = (world.hub.clone(), world.git.clone(), world.ctx.clone(), bad);
        let leased_before = pause_while_trees_busy(&mut world, &tip, move || {
            if same_base {
                open_regression_in(&hub, &at, &[]);
            } else {
                record_compared(&hub, &git, &ctx, &at, Outcome::Fail, &["b.txt"]);
            }
        });
        let reply = land(&world, "mine");
        assert_eq!(reply.exit, Exit::Success, "{same_base}: {}", reply.text);
        assert_eq!(runs(&world), 0, "{same_base}");
        assert_eq!(world.trees.leased.lock().unwrap().len(), leased_before);
        assert!(!world.trees.replay_waits(), "{same_base}");
        assert!(world.trees.lease_landing("next", &tip).unwrap().is_some());
    }
}

#[test]
fn a_queued_comparison_at_a_different_base_without_applicable_evidence_still_replays() {
    let mut world = own_fault();
    let old = world.git.tip_now();
    world.git.land_other(&[("lib/deep/b.txt", "later")]);
    let tip = world.git.tip_now();
    let (hub, git, ctx) = (world.hub.clone(), world.git.clone(), world.ctx.clone());
    let leased_before = pause_while_trees_busy(&mut world, &tip, move || {
        record_compared(&hub, &git, &ctx, &old, Outcome::Pass, &["lib"]);
    });
    let reply = land(&world, "bad");
    assert_eq!(reply.exit, Exit::CheckFailed, "{}", reply.text);
    assert_eq!(runs(&world), 1);
    assert_eq!(world.trees.leased.lock().unwrap().len(), leased_before + 1);
    assert!(!world.trees.replay_waits());
}
