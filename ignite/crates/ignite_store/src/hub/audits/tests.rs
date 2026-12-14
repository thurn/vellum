use super::*;
use crate::hub::open_in_memory;
use ignite_core::fleet::{CloudPolicy, FleetSettings};
use ignite_core::ids::{InputHash, TicketId};
use ignite_core::tipround::PortableTipBudget;

fn pin() -> Commit {
    Commit::new("a".repeat(40)).unwrap()
}
fn start() -> Timestamp {
    Timestamp::parse("2026-12-13T05:00:00.000Z").unwrap()
}
fn setup() -> Connection {
    let db = open_in_memory().unwrap();
    let config = Audits {
        persistent_percent: 2.,
        differential_families: vec!["random".into(), "novel".into(), "trace".into()],
        ui_families: vec!["seeds".into()],
        ..Audits::default()
    };
    publish(&db, &config).unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES(?1,?1,?2)",
        params![pin().as_str(), start().to_string()],
    )
    .unwrap();
    db
}

fn poll(master: Commit) -> AuditRequest {
    AuditRequest::Poll {
        master,
        os: Os::Linux,
        cores: 10,
        available: vec!["random".into(), "seeds".into()],
    }
}

fn finish_run(id: i64, cpu_s: f64, outcome: Option<Outcome>) -> AuditRequest {
    AuditRequest::Finish(Completion {
        id,
        cpu_s,
        outcome,
        finds: vec![],
        report: None,
        stopped: false,
    })
}

#[test]
fn only_a_real_execution_on_master_pays_a_persisted_sample_debt() {
    let mut db = setup();
    let key = ResultKey {
        check: "unit:case".parse().unwrap(),
        hash: InputHash::new("b".repeat(64)).unwrap(),
        platform: None,
    };
    let selection = TipSelection {
        commit: pin(),
        portable: PortableTipBudget {
            after: vec![key.clone()],
            billions: 0.,
        },
        native: BTreeMap::new(),
    };
    meta::put(&db, "tip_selection", &selection).unwrap();
    snapshot(&db, &pin()).unwrap();
    let at = start().plus_seconds(100.);
    let req = poll(pin());
    assert!(
        work(&mut db, "host", &req, start())
            .unwrap()
            .assigned
            .is_none()
    );
    let stale = poll(Commit::new("b".repeat(40)).unwrap());
    assert!(
        work(&mut db, "host", &stale, at)
            .unwrap()
            .assigned
            .is_none()
    );
    let reply = work(&mut db, "host", &req, at).unwrap();
    assert!((reply.debt_cpu_s - 20.).abs() < 1e-8);
    let job = reply.assigned.unwrap();
    assert_eq!(job.omitted.as_ref(), Some(&key));
    assert_eq!(job.commit, pin());
    assert!(work(&mut db, "host", &req, at).unwrap().assigned.is_none());
    work(&mut db, "host", &finish_run(job.id, 3., None), at).unwrap();
    let retry = work(&mut db, "host", &req, at).unwrap().assigned.unwrap();
    assert_eq!(job.omitted, retry.omitted);
    work(
        &mut db,
        "host",
        &finish_run(retry.id, 0., Some(Outcome::Pass)),
        at,
    )
    .unwrap();
    let real = work(&mut db, "host", &req, at).unwrap().assigned.unwrap();
    assert_eq!(job.omitted, real.omitted);
    let done = finish_run(real.id, 10., Some(Outcome::Fail));
    work(&mut db, "other", &done, at).unwrap();
    assert!((load(&db, "host").unwrap().due[0] - 10.).abs() < 1e-8);
    for _ in 0..2 {
        work(&mut db, "host", &done, at).unwrap();
    }
    let after = work(&mut db, "host", &req, at).unwrap();
    assert!((after.debt_cpu_s - 10.).abs() < 1e-8);
    assert_eq!(after.assigned.unwrap().lane, Lane::Differential);
    let report = work(&mut db, "host", &AuditRequest::Status, at).unwrap();
    assert_eq!(
        (
            report.samples,
            report.sampled_failures,
            report.sampled_population
        ),
        (1, 1, 1)
    );
    assert!((report.weighted_failure_rate.unwrap() - 1.).abs() < 1e-8);
    assert!(report.healthy);
    let stale = work(
        &mut db,
        "host",
        &AuditRequest::Health,
        at.plus_seconds(3601.),
    )
    .unwrap();
    assert!(!stale.healthy && !stale.overdue);
    let late = work(
        &mut db,
        "host",
        &AuditRequest::Health,
        at.plus_seconds(86_401.),
    )
    .unwrap();
    assert!(late.overdue && !late.healthy);
    let prior = policy(&db).unwrap();
    publish(&db, &Audits::default()).unwrap();
    assert_eq!(
        work(&mut db, "host", &req, at).unwrap(),
        AuditReply::default()
    );
    assert_eq!(load(&db, "host").unwrap(), Budget::default());
    publish(&db, &prior).unwrap();
    assert!(
        !work(&mut db, "host", &AuditRequest::Health, at)
            .unwrap()
            .healthy
    );
    assert!(work(&mut db, "host", &req, at).unwrap().healthy);
}

fn status(db: &mut Connection, at: Timestamp) -> String {
    work(db, "host", &AuditRequest::Status, at)
        .unwrap()
        .status_text()
}

#[test]
fn status_tells_unmeasured_from_none_due_and_a_family_without_results_yields_its_turn() {
    let mut db = setup();
    let none = AuditRequest::Poll {
        master: pin(),
        os: Os::Linux,
        cores: 10,
        available: vec![],
    };
    work(&mut db, "host", &none, start()).unwrap();
    work(&mut db, "host", &none, start().plus_seconds(3600.)).unwrap();
    let text = status(&mut db, start().plus_seconds(3600.));
    assert!(text.contains("Debt 0.0 CPU seconds"), "{text}");
    assert!(text.contains("None due: no run executed"), "{text}");
    assert!(text.contains("Omitted checks none due"), "{text}");

    // With no saved list of omitted checks, only the two lanes that have work accrue.
    let req = AuditRequest::Poll {
        master: pin(),
        os: Os::Linux,
        cores: 10,
        available: vec!["random".into(), "novel".into()],
    };
    let at = start().plus_seconds(3700.);
    let first = work(&mut db, "host", &req, at).unwrap();
    assert!((first.debt_cpu_s - 5.).abs() < 1e-8, "{}", first.debt_cpu_s);
    let first = first.assigned.unwrap();
    assert_eq!(
        (first.lane, first.family.as_str()),
        (Lane::Differential, "novel")
    );
    work(&mut db, "host", &finish_run(first.id, 0.2, None), at).unwrap();
    let text = status(&mut db, at);
    assert!(text.contains("Unmeasured: no run executed"), "{text}");
    assert!(text.contains("0 never started"), "{text}");
    assert!(text.contains("1 stopped without a result"), "{text}");

    // `novel` spent less CPU than nothing, but its last run gave no result.
    let later = at.plus_seconds(10.);
    let second = work(&mut db, "host", &req, later)
        .unwrap()
        .assigned
        .unwrap();
    assert_eq!(second.family, "random");
    work(&mut db, "host", &finish_run(second.id, 0., None), later).unwrap();
    let last = at.plus_seconds(20.);
    let third = work(&mut db, "host", &req, last).unwrap().assigned.unwrap();
    assert_eq!(
        third.family, "novel",
        "the longest-failed family goes first"
    );
    work(
        &mut db,
        "host",
        &finish_run(third.id, 4., Some(Outcome::Pass)),
        last,
    )
    .unwrap();
    let text = status(&mut db, last);
    assert!(
        text.contains("Last 24 hours: 1 runs executed using 4.0 CPU seconds"),
        "{text}"
    );
    assert!(text.contains("1 never started"), "{text}");
    assert!(text.contains("Debt 2.0 CPU seconds"), "{text}");
}

/// A run the machine stopped to give its landing tree to a landing counts as stopped, even
/// when it was stopped before any command used CPU, and its debt stays unpaid.
#[test]
fn a_run_stopped_for_a_landing_counts_as_stopped_and_leaves_its_debt() {
    let mut db = setup();
    let req = AuditRequest::Poll {
        master: pin(),
        os: Os::Linux,
        cores: 10,
        available: vec!["random".into()],
    };
    work(&mut db, "host", &req, start()).unwrap();
    let at = start().plus_seconds(3600.);
    let job = work(&mut db, "host", &req, at).unwrap().assigned.unwrap();
    let stopped = AuditRequest::Finish(Completion {
        id: job.id,
        cpu_s: 0.,
        outcome: None,
        finds: vec![],
        report: None,
        stopped: true,
    });
    work(&mut db, "host", &stopped, at).unwrap();
    let text = status(&mut db, at);
    assert!(text.contains("0 never started"), "{text}");
    assert!(text.contains("1 stopped without a result"), "{text}");
    assert!(!text.contains("Debt 0.0 CPU seconds"), "{text}");
}

fn capacity(db: &Connection, enabled: bool) {
    let settings = FleetSettings {
        cloud: Some(CloudPolicy {
            enabled,
            max_sessions: 5,
            codex_sessions: 0,
        }),
        ..FleetSettings::default()
    };
    meta::put(db, "fleet", &settings).unwrap();
}

#[test]
fn one_nightly_budget_survives_restarts_stops_and_duplicate_completions() {
    let mut db = setup();
    let t = start();
    assert!(nightly::offers(&db, t, -480).unwrap().is_empty());
    let (_, shortfall) = nightly::status(&db).unwrap();
    assert!((shortfall - 216_000.).abs() < 1e-8);
    capacity(&db, true);
    let offers = nightly::offers(&db, t, -480).unwrap();
    assert_eq!(offers.len(), 4);
    let ticket = TicketId::new("W1234").unwrap();
    nightly::mark(&db, &offers[0], &ticket).unwrap();
    assert_eq!(nightly::offers(&db, t, -480).unwrap().len(), 3);
    let req = AuditRequest::Nightly { ticket };
    let run = work(&mut db, "cloud-a", &req, t).unwrap().assigned.unwrap();
    assert_eq!(run.commit, pin());
    assert_eq!(run.expires, Some(t.plus_seconds(9. * 3600.)));
    assert!(
        work(&mut db, "cloud-a", &req, t)
            .unwrap()
            .assigned
            .is_none()
    );
    let done = finish_run(run.id, 155., Some(Outcome::Pass));
    for _ in 0..2 {
        work(&mut db, "cloud-a", &done, t).unwrap();
    }
    let (spent, left) = nightly::status(&db).unwrap();
    assert!((spent - 155.).abs() < 1e-8);
    assert!((spent + left - 216_000.).abs() < 1e-8);
    capacity(&db, false);
    assert!(
        work(&mut db, "cloud-a", &req, t)
            .unwrap()
            .assigned
            .is_none()
    );
    capacity(&db, true);
    assert!(
        work(&mut db, "cloud-a", &req, t.plus_seconds(9. * 3600.))
            .unwrap()
            .assigned
            .is_none()
    );
    db.execute("UPDATE audit_nights SET spent_s = limit_s", [])
        .unwrap();
    assert!(
        work(&mut db, "cloud-a", &req, t)
            .unwrap()
            .assigned
            .is_none()
    );
}

#[test]
fn only_confirmed_minimized_product_fixes_graduate_and_each_gets_one_credit() {
    use crate::hub::{findings, fix_outcomes};
    use ignite_core::protocol::hub::FixOutcome;
    let mut db = setup();
    let id = "W1234";
    db.execute(
        "INSERT INTO tickets(id,title,created_at,created_by,updated_at,version,metadata) VALUES
        (?1,'finding',?2,'tester',?2,1,json_object('minimized_reproducer','unit:small'))",
        params![id, start().to_string()],
    )
    .unwrap();
    for check in ["random:17", "random:88"] {
        findings::discovered(&db, id, &check.parse().unwrap(), start()).unwrap();
    }
    let history = [pin()];
    let credit = |db: &mut Connection| {
        work(db, "host", &AuditRequest::Credits, start())
            .unwrap()
            .credits
    };
    let mut landed = fix_outcomes::LandingFix {
        outcome: FixOutcome::TestOnly,
        commit: Some(pin()),
        gate: BTreeMap::new(),
        prior_commits: Vec::new(),
    };
    fix_outcomes::record_close(&db, id, 1, start(), Some(&landed)).unwrap();
    assert!(credit(&mut db).is_empty());
    assert!(graduates(&db, &history).unwrap().is_empty());
    landed.outcome = FixOutcome::Product;
    fix_outcomes::record_close(&db, id, 2, start(), Some(&landed)).unwrap();
    assert!(graduates(&db, &[]).unwrap().is_empty());
    let required = graduates(&db, &history).unwrap();
    assert_eq!(required.len(), 1);
    assert_eq!(required[0].as_str(), "unit:small");
    let credited = credit(&mut db);
    assert_eq!(credited.len(), 1);
    assert_eq!(credited[0].0, required[0]);
    publish(&db, &Audits::default()).unwrap();
    assert!(graduates(&db, &history).unwrap().is_empty());
    assert!(credit(&mut db).is_empty());
}

#[test]
fn a_funded_matrix_uses_the_same_night_and_cannot_report_a_different_master() {
    use crate::hub::tip_coverage::native as native_coverage;
    use ignite_core::tipround::native::{Request, Schedule};
    let mut db = setup();
    capacity(&db, true);
    native_coverage::publish(
        &db,
        &[Schedule {
            family: "full".into(),
            platform: Os::Linux,
            host: None,
            hours: 24,
            cloud: true,
        }],
        start(),
    )
    .unwrap();
    let t = start();
    nightly::reserve_matrices(&db, &BTreeMap::from([("full".into(), 120)])).unwrap();
    let offers = nightly::offers(&db, t, -480).unwrap();
    assert_eq!(offers.len(), 5);
    let matrix = offers.iter().find(|o| o.matrix).unwrap();
    assert!((matrix.cpu_s - 7200.).abs() < 1e-8);
    assert!((offers.iter().map(|o| o.cpu_s).sum::<f64>() - 216_000.).abs() < 1e-8);
    let ticket = TicketId::new("W1234").unwrap();
    nightly::mark(&db, matrix, &ticket).unwrap();
    let req = AuditRequest::Nightly { ticket };
    let job = work(&mut db, "cloud-a", &req, t).unwrap().assigned.unwrap();
    assert_eq!(job.max_cpu_s, Some(7200));
    let held = job.matrix.unwrap();
    let finish = |target| {
        AuditRequest::Finish(Completion {
            id: job.id,
            cpu_s: 315.,
            outcome: Some(Outcome::Pass),
            finds: Vec::new(),
            report: Some(Request::Report {
                family: "full".into(),
                platform: Os::Linux,
                target,
                attempt: held.attempt,
                passed: 2,
                total: 2,
                failed: None,
                incomplete: None,
                missing_manifest: false,
            }),
            stopped: false,
        })
    };
    assert!(
        work(
            &mut db,
            "cloud-a",
            &finish(Commit::new("b".repeat(40)).unwrap()),
            t
        )
        .is_err()
    );
    let reply = work(&mut db, "cloud-a", &finish(pin()), t).unwrap();
    assert!((reply.matrix_cpu_s - 315.).abs() < 1e-8);
    assert!((reply.matrix_shortfall_s - 6885.).abs() < 1e-8);
    assert!((reply.nightly_shortfall_s - 215_685.).abs() < 1e-8);
    assert_eq!(
        native_coverage::active(&db).unwrap()[0].verified,
        Some(pin())
    );
    assert!(
        work(&mut db, "cloud-a", &req, t)
            .unwrap()
            .assigned
            .is_none()
    );
    assert!(
        work(&mut db, "cloud-a", &AuditRequest::Credits, t)
            .unwrap()
            .credits
            .is_empty()
    );
}
