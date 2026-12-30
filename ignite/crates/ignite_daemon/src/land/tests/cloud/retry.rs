use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use ignite_core::config::{LandMode, Os};
use ignite_core::ids::MachineId;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::hub::{
    BaselineResolution, ComparedCheck, ComparisonRequest, ComparisonStep, ResultKey,
};
use ignite_core::traits::Hub;

use super::{Container, Fixture, git};
use crate::hubclient::tests::FakeHttpHub;

/// A worker repairs a named failure and retries with one landing command per edit.
#[test]
fn a_cloud_worker_rechecks_a_refused_gate_in_its_next_landing() {
    let mut container = Container::new(
        Fixture::checkout_only(1),
        vec![("unit:a", vec!["a.txt"]), ("lint:b", vec!["b.txt"])],
    );
    container.ctx.machine = MachineId::new("cloud-retry").unwrap();
    container.ctx.config.land.mode = LandMode::Verdict;
    Arc::get_mut(&mut container.landing).unwrap().emergency_db = Some(Arc::new(Mutex::new(
        ignite_store::local::open_in_memory().unwrap(),
    )));
    let hub = FakeHttpHub::start(|method, url, _| {
        assert_eq!((method, url), ("GET", "/cloud/v1/regressions/open"));
        (200, r#"{"regressions":[]}"#.to_owned())
    });
    *container.hub.gate_reader.lock().unwrap() = Some(crate::cloud::tests::cloud_hub_for(
        hub.port,
        "T.1".parse().unwrap(),
    ));
    container.gate.broken_by.lock().unwrap().extend([
        ("unit:a", "a.txt", "broken\n"),
        ("unit:a", "a.txt", "still broken\n"),
    ]);
    let path = &container.lease.path;
    Fixture::edit(path, &[("a.txt", "broken\n")], "break a");

    let refused = container.land();
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(refused.text.contains("FAIL     unit:a"), "{}", refused.text);
    assert!(!refused.text.contains("ignite test"), "{}", refused.text);
    let details = refused.json.unwrap();
    let next = details["next"].as_str().unwrap();
    assert!(
        next.contains("commit before running `ignite land`"),
        "{next}"
    );
    assert_eq!(container.gate.passes.lock().unwrap().len(), 1);
    let reads_before_retry = hub.seen.lock().unwrap().len();

    let edited = Fixture::edit(path, &[("a.txt", "still broken\n")], "try a fix");
    let refused = container.land();
    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    assert!(
        refused.text.contains("commit before running"),
        "{}",
        refused.text
    );
    assert_eq!(container.gate.passes.lock().unwrap().len(), 1);
    assert_eq!(
        container.gate.checks_runs.lock().unwrap().last().unwrap().1,
        ["unit:a"]
    );
    assert_eq!(hub.seen.lock().unwrap().len() - reads_before_retry, 2);
    assert!(container.hub.hub.landings().is_empty());
    container.assert_back_on_branch(&edited);

    Fixture::edit(path, &[("a.txt", "fixed\n")], "fix a");
    let landed = container.land();
    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    let passes = container.gate.passes.lock().unwrap();
    assert_eq!(passes.len(), 2);
    assert!(!passes[1].iter().any(|check| check == "unit:a"));
    let pushed = container.ctx.git.tip("main").unwrap();
    assert_eq!(
        git(path, &["show", &format!("{pushed}:a.txt")]).trim(),
        "fixed"
    );
}

/// Another container saw `unit:both` fail at an older commit, and the hub learns that the fleet
/// saw the same failure only while the first landing reports it. That landing is refused. The
/// second must run the check at the tip in the container's one checkout, and reports what it saw
/// there, so that the hub can name the failure's repair.
#[test]
fn a_superseded_comparison_runs_at_the_tip_in_the_containers_next_landing() {
    let mut f = Fixture::checkout_only(1);
    let seen = f.land_other(&[("b.txt", "broken\n")], "break b");
    f.land_other(&[("lib/c.txt", "later\n")], "advance staging");
    let mut container = Container::new(f, vec![("unit:both", vec!["a.txt", "b.txt"])]);
    container.ctx.machine = MachineId::new("cloud-retry").unwrap();
    let broken = ("unit:both", "b.txt", "broken\n");
    container.gate.broken_by.lock().unwrap().push(broken);
    *container.hub.comparison_db.lock().unwrap() =
        Some(ignite_store::hub::open_in_memory().unwrap());
    let tip = container.ctx.git.tip("main").unwrap();
    let answers = [
        BaselineResolution::Moved { tip: tip.clone() },
        BaselineResolution::Repair {
            ticket: "Trepair".parse().unwrap(),
        },
    ];
    *container.hub.cloud_baselines.lock().unwrap() = Some(answers.into());
    let check: ignite_core::ids::CheckName = "unit:both".parse().unwrap();
    let hash = "e".repeat(64);
    let verdict = ComparedCheck {
        express: None,
        check: check.clone(),
        outcome: Outcome::Fail,
        failed_key: Some(ResultKey {
            check: check.clone(),
            platform: None,
            hash: hash.parse().unwrap(),
        }),
        platform: None,
        inputs: vec!["b.txt".to_owned(), "lib".to_owned()],
        output: "said".to_owned(),
    };
    let checks = vec![check];
    for step in [
        ComparisonStep::Begin {
            commit: seen.clone(),
            checks: checks.clone(),
        },
        ComparisonStep::End {
            commit: seen.clone(),
            checks,
            verdicts: vec![verdict],
        },
    ] {
        let ask = ComparisonRequest {
            ticket: "T.2".parse().unwrap(),
            os: Os::current().unwrap(),
            step,
        };
        container.hub.comparisons(&ask).unwrap();
    }
    container
        .hub
        .verifies_superseded
        .store(true, Ordering::SeqCst);
    Fixture::edit(&container.lease.path, &[("a.txt", "mine\n")], "edit a");

    let refused = container.land();

    assert_eq!(refused.exit, Exit::CheckFailed, "{}", refused.text);
    let said = "a newer fleet run superseded the failure";
    assert!(refused.text.contains(said), "{}", refused.text);
    assert!(container.gate.checks_runs.lock().unwrap().is_empty());
    {
        let db = container.hub.comparison_db.lock().unwrap();
        db.as_ref()
            .unwrap()
            .execute_batch(&format!(
                "INSERT INTO records (id, machine, verb, class, queued_s, wall_s, cpu_s, peak_mb,
                                      commit_sha, ignite, at)
                 VALUES (1, 'm-9', 'tip', 'tip', 0, 0, 0, 0, '{seen}', 'x', 'x');
                 INSERT INTO results (check_name, hash, outcome, machine, record, at, last_lookup)
                 VALUES ('unit:both', '{hash}', 'fail', 'm-9', 1, 'x', 'x');"
            ))
            .unwrap();
    }

    let landed = container.land();

    assert_eq!(landed.exit, Exit::Success, "{}", landed.text);
    assert!(landed.text.contains("Trepair"), "{}", landed.text);
    assert_eq!(container.gate.checks_runs.lock().unwrap().len(), 1);
    let reports = container.hub.baseline_reports.lock().unwrap();
    let sent: Vec<_> = reports
        .iter()
        .map(|report| (&report.baseline, report.superseded))
        .collect();
    assert_eq!(sent, [(&seen, true), (&tip, false)]);
}
