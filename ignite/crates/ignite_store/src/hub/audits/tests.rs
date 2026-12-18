use super::*;
use crate::hub::open_in_memory;
use ignite_core::fleet::{CloudPolicy, FleetSettings};
use ignite_core::ids::{InputHash, TicketId};
use ignite_core::tipround::PortableTipBudget;
use std::collections::BTreeSet;

fn pin() -> Commit {
    Commit::new("a".repeat(40)).unwrap()
}
pub(super) fn start() -> Timestamp {
    Timestamp::parse("2026-12-13T05:00:00.000Z").unwrap()
}
pub(super) fn setup() -> Connection {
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
    let local = nightly::offers(&db, t, -480, &BTreeSet::new()).unwrap();
    assert_eq!(local.len(), 4);
    assert!(local.iter().all(|o| !o.cloud));
    let (_, shortfall) = nightly::status(&db).unwrap();
    assert!((shortfall - 216_000.).abs() < 1e-8);
    capacity(&db, true);
    let offers = nightly::offers(&db, t, -480, &BTreeSet::new()).unwrap();
    assert_eq!(offers.len(), 4);
    let ticket = TicketId::new("W1234").unwrap();
    nightly::mark(&db, &offers[0], &ticket).unwrap();
    assert_eq!(
        nightly::offers(&db, t, -480, &BTreeSet::new())
            .unwrap()
            .len(),
        3
    );
    let req = AuditRequest::Nightly { ticket };
    let lost = work(&mut db, "cloud-a", &req, t).unwrap().assigned.unwrap();
    assert_eq!(lost.commit, pin());
    assert_eq!(lost.expires, Some(t.plus_seconds(9. * 3600.)));
    // Only the session holding the ticket asks for its work, so a run still open when it
    // asks again belongs to a process that was stopped, and is ended without a result.
    let run = work(&mut db, "cloud-a", &req, t).unwrap().assigned.unwrap();
    assert_ne!(run.id, lost.id);
    work(
        &mut db,
        "cloud-a",
        &finish_run(lost.id, 900., Some(Outcome::Pass)),
        t,
    )
    .unwrap();
    let done = finish_run(run.id, 155., Some(Outcome::Pass));
    for _ in 0..2 {
        work(&mut db, "cloud-a", &done, t).unwrap();
    }
    let (spent, left) = nightly::status(&db).unwrap();
    assert!((spent - 155.).abs() < 1e-8);
    assert!((spent + left - 216_000.).abs() < 1e-8);
    let declined = |db: &mut Connection, at: Timestamp| {
        let reply = work(db, "cloud-a", &req, at).unwrap();
        assert!(reply.assigned.is_none());
        reply.declined
    };
    capacity(&db, false);
    assert!(declined(&mut db, t).unwrap().contains("cloud pool is off"));
    let local = work(&mut db, "host", &req, t).unwrap().assigned.unwrap();
    assert_eq!(local.commit, pin());
    work(
        &mut db,
        "host",
        &finish_run(local.id, 12., Some(Outcome::Pass)),
        t,
    )
    .unwrap();
    capacity(&db, true);
    assert!(
        declined(&mut db, t.plus_seconds(9. * 3600.))
            .unwrap()
            .contains("expired")
    );
    db.execute("UPDATE audit_nights SET spent_s = limit_s", [])
        .unwrap();
    assert_eq!(declined(&mut db, t), None);
}

#[test]
fn a_night_that_leaves_a_family_unverified_reports_it_once_it_expires() {
    let mut db = setup();
    capacity(&db, true);
    let t = start();
    let offers = nightly::offers(&db, t, -480, &BTreeSet::new()).unwrap();
    let names: Vec<_> = offers.iter().map(|o| o.family.clone()).collect();
    for (i, offer) in offers.iter().enumerate() {
        nightly::mark(&db, offer, &TicketId::new(format!("W{i}")).unwrap()).unwrap();
    }
    // The first family runs nearly all of its allowance; the others run one batch that has
    // no result.
    for (i, offer) in offers.iter().enumerate() {
        let req = AuditRequest::Nightly {
            ticket: TicketId::new(format!("W{i}")).unwrap(),
        };
        let job = work(&mut db, "cloud-a", &req, t).unwrap().assigned.unwrap();
        let (cpu, outcome) = if i == 0 {
            (offer.cpu_s - 100., Some(Outcome::Pass))
        } else {
            (400., None)
        };
        work(&mut db, "cloud-a", &finish_run(job.id, cpu, outcome), t).unwrap();
    }
    assert!(nightly::shortfalls(&db, t).unwrap().is_empty());
    let after = t.plus_seconds(9. * 3600.);
    let short = nightly::shortfalls(&db, after).unwrap();
    let short_names: Vec<_> = short.iter().map(|s| s.family.clone()).collect();
    assert_eq!(short_names, names[1..]);
    assert_eq!(short[0].empty, 1);
    assert!((short[0].empty_s - 400.).abs() < 1e-8);
    assert_eq!(short[0].batches, 0);
    assert!(
        nightly::shortfalls(&db, after.plus_seconds(86_400.))
            .unwrap()
            .is_empty()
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

fn matrix_pass(job: &Assignment, target: Commit) -> AuditRequest {
    use ignite_core::tipround::native::Request;
    let held = job.matrix.as_ref().unwrap();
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
            failures: Vec::new(),
            missing_manifest: false,
            stopped: false,
        }),
        stopped: false,
    })
}

fn fund_matrix(db: &Connection, at: Timestamp, id: &str) -> AuditRequest {
    let offers = nightly::offers(db, at, -480, &BTreeSet::new()).unwrap();
    let matrix = offers.iter().find(|o| o.matrix).unwrap();
    let ticket = TicketId::new(id).unwrap();
    nightly::mark(db, matrix, &ticket).unwrap();
    AuditRequest::Nightly { ticket }
}

fn setup_matrix() -> Connection {
    use crate::hub::tip_coverage::native as native_coverage;
    use ignite_core::tipround::native::Schedule;
    let db = setup();
    capacity(&db, true);
    native_coverage::publish(
        &db,
        &[Schedule {
            family: "full".into(),
            platform: Os::Linux,
            host: None,
            hours: 24,
            cloud: true,
            reserved: false,
            cpu_minutes: None,
        }],
        start(),
    )
    .unwrap();
    nightly::reserve_matrices(&db, &BTreeMap::from([("full".into(), 120)])).unwrap();
    db
}

#[test]
fn a_funded_matrix_uses_the_same_night_and_cannot_report_a_different_master() {
    use crate::hub::tip_coverage::native as native_coverage;
    let mut db = setup_matrix();
    let t = start();
    let offers = nightly::offers(&db, t, -480, &BTreeSet::new()).unwrap();
    assert_eq!(offers.len(), 5);
    let matrix = offers.iter().find(|o| o.matrix).unwrap();
    assert!((matrix.cpu_s - 7200.).abs() < 1e-8);
    assert!((offers.iter().map(|o| o.cpu_s).sum::<f64>() - 216_000.).abs() < 1e-8);
    let ticket = TicketId::new("W1234").unwrap();
    nightly::mark(&db, matrix, &ticket).unwrap();
    let req = AuditRequest::Nightly { ticket };
    let job = work(&mut db, "cloud-a", &req, t).unwrap().assigned.unwrap();
    assert_eq!(job.max_cpu_s, Some(7200));
    let finish = |target| matrix_pass(&job, target);
    assert!(
        work(
            &mut db,
            "cloud-a",
            &finish(Commit::new("b".repeat(40)).unwrap()),
            t
        )
        .is_err()
    );
    let late = t.plus_seconds(9. * 3600. - 1.);
    let reply = work(&mut db, "cloud-a", &finish(pin()), late).unwrap();
    assert!((reply.matrix_cpu_s - 315.).abs() < 1e-8);
    assert!((reply.matrix_shortfall_s - 6885.).abs() < 1e-8);
    assert!((reply.nightly_shortfall_s - 215_685.).abs() < 1e-8);
    assert_eq!(
        native_coverage::active(&db).unwrap()[0].verified,
        Some(pin())
    );
    let again = work(&mut db, "cloud-a", &req, late).unwrap();
    assert!(again.assigned.is_none());
    assert_eq!(again.declined, None);
    assert!(
        work(&mut db, "cloud-a", &AuditRequest::Credits, late)
            .unwrap()
            .credits
            .is_empty()
    );

    let next = t.plus_seconds(86_400.);
    let master = Commit::new("b".repeat(40)).unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES(?1,?1,?2)",
        params![master.as_str(), next.to_string()],
    )
    .unwrap();
    let req = fund_matrix(&db, next, "W1235");
    let second = work(&mut db, "cloud-a", &req, next)
        .unwrap()
        .assigned
        .unwrap();
    assert_eq!(second.commit, master);
    assert_eq!(second.max_cpu_s, Some(7200));
    let pass = matrix_pass(&second, master);
    for _ in 0..2 {
        let done = work(&mut db, "cloud-a", &pass, next).unwrap();
        assert!((done.matrix_cpu_s - 315.).abs() < 1e-8);
    }
    let again = work(&mut db, "cloud-a", &req, next).unwrap();
    assert!(again.assigned.is_none());
    assert_eq!(again.declined, None);
    assert_eq!(
        native_coverage::active(&db).unwrap()[0].due,
        next.plus_seconds(86_400.)
    );
}

#[test]
fn a_saved_matrix_report_only_pays_for_its_own_night() {
    let mut db = setup_matrix();
    let t = start();
    let first = fund_matrix(&db, t, "W1234");
    let job = work(&mut db, "cloud-a", &first, t)
        .unwrap()
        .assigned
        .unwrap();
    let next = t.plus_seconds(86_400.);
    let second = fund_matrix(&db, next, "W1235");
    let saved = work(&mut db, "cloud-a", &matrix_pass(&job, pin()), next).unwrap();
    assert!(saved.matrix_cpu_s.abs() < 1e-8);
    let retry = work(&mut db, "cloud-a", &second, next)
        .unwrap()
        .assigned
        .unwrap();
    assert_eq!(retry.max_cpu_s, Some(7200));
}

#[test]
fn an_interrupted_matrix_keeps_its_pin_across_nights_and_fences_the_old_attempt() {
    let mut db = setup_matrix();
    let t = start();
    let first = fund_matrix(&db, t, "W1234");
    let job = work(&mut db, "cloud-a", &first, t)
        .unwrap()
        .assigned
        .unwrap();
    let next = t.plus_seconds(86_400.);
    let advanced = Commit::new("b".repeat(40)).unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES(?1,?1,?2)",
        params![advanced.as_str(), next.to_string()],
    )
    .unwrap();
    let second = fund_matrix(&db, next, "W1235");
    let retry = work(&mut db, "cloud-a", &second, next)
        .unwrap()
        .assigned
        .unwrap();
    assert_eq!(retry.commit, pin());
    assert!(work(&mut db, "cloud-a", &matrix_pass(&job, pin()), next).is_err());
    work(&mut db, "cloud-a", &finish_run(retry.id, 25., None), next).unwrap();
    let early = work(&mut db, "cloud-a", &second, next.plus_seconds(299.)).unwrap();
    assert!(early.assigned.is_none() && early.declined.is_some());
    let at = next.plus_seconds(300.);
    let resumed = work(&mut db, "cloud-a", &second, at)
        .unwrap()
        .assigned
        .unwrap();
    assert_eq!(resumed.commit, pin());
    assert_eq!(resumed.max_cpu_s, Some(7175));
    let done = work(&mut db, "cloud-a", &matrix_pass(&resumed, pin()), at).unwrap();
    assert!((done.matrix_cpu_s - 340.).abs() < 1e-8);
}

#[test]
fn a_paused_fleet_gets_no_offers_but_an_unfiled_night_still_counts_as_short() {
    use crate::hub::fleet;
    let db = setup();
    capacity(&db, true);
    let t = start();
    fleet::set_paused_everywhere(&db, true, t).unwrap();
    assert!(
        nightly::offers(&db, t, -480, &BTreeSet::new())
            .unwrap()
            .is_empty()
    );
    let after = t.plus_seconds(9. * 3600.);
    let short = nightly::shortfalls(&db, after).unwrap();
    assert_eq!(short.len(), 4);
    assert!(short.iter().all(|s| s.ticket.is_none() && s.batches == 0));
}

fn offline_with_debt() -> (Connection, Timestamp) {
    let mut db = setup();
    let t0 = start();
    let register = |db: &Connection, id: &str, name: &str, os: &str, seen: Timestamp| {
        db.execute(
            "INSERT INTO machines (id, name, os, cores, memory_mb, families, version, last_seen)
             VALUES (?1, ?2, ?3, 16, 65536, '[]', 'v1', ?4)
             ON CONFLICT(id) DO UPDATE SET last_seen = excluded.last_seen",
            rusqlite::params![id, name, os, seen.to_string()],
        )
        .unwrap();
    };
    register(&db, "m-linux", "cygnus", "linux", t0);
    register(&db, "m-macos", "jarvis", "macos", t0);

    // Give m-linux an audit debt at t0 + 100s and then let it go silent past 24 hours.
    let linux_poll = poll(pin());
    work(&mut db, "m-linux", &linux_poll, t0).unwrap();
    work(&mut db, "m-linux", &linux_poll, t0.plus_seconds(100.)).unwrap();

    // At t0 + 25h, m-linux is silent (offline) and its debt is > 24h old, while m-macos is
    // online and healthy.
    let later = t0.plus_seconds(25. * 3_600.);
    assert!(
        load(&db, "m-linux").unwrap().overdue(later),
        "m-linux balance must be overdue at t0 + 25h"
    );
    register(&db, "m-macos", "jarvis", "macos", later);
    let mac_poll = AuditRequest::Poll {
        master: pin(),
        os: Os::Macos,
        cores: 10,
        available: vec!["random".into(), "seeds".into()],
    };
    let reply = work(&mut db, "m-macos", &mac_poll, later).unwrap();
    assert!(
        reply.healthy && !reply.overdue,
        "offline machine's overdue balance must not mark fleet overdue: {reply:?}"
    );

    (db, later)
}

fn return_host(db: &Connection, now: Timestamp) {
    db.execute(
        "UPDATE machines SET last_seen=?1 WHERE id='m-linux'",
        [now.to_string()],
    )
    .unwrap();
}

#[test]
fn offline_machines_overdue_audit_balance_does_not_suspend_online_hosts() {
    let (mut db, later) = offline_with_debt();
    return_host(&db, later);
    let after_return = work(&mut db, "m-macos", &AuditRequest::Health, later).unwrap();
    assert!(
        !after_return.healthy && after_return.overdue,
        "returning online machine's overdue balance must report overdue: {after_return:?}"
    );
}

fn repay_audits(db: &mut Connection, now: Timestamp) {
    // Only measured audit work on the returning machine clears its two unpaid lanes.
    for _ in 0..2 {
        let audit = work(db, "m-linux", &poll(pin()), now)
            .unwrap()
            .assigned
            .unwrap();
        let due = load(db, "m-linux").unwrap().due[audit.lane as usize];
        let done = finish_run(audit.id, due, Some(Outcome::Pass));
        work(db, "m-linux", &done, now).unwrap();
    }
    assert_eq!(health(db, now).unwrap(), (true, false));
}

#[test]
fn native_and_cloud_reports_survive_a_returning_hosts_debt_and_repayment() {
    use crate::hub::{candidate_round, tip_coverage::native};
    use ignite_core::ids::MachineId;
    use ignite_core::tipround::{
        native::{Request, Schedule},
        shared::Policy,
    };

    let (mut db, now) = offline_with_debt();
    capacity(&db, true);
    let mut policy = Policy::default();
    policy.candidate.enabled = true;
    policy.family_shares = true;
    policy.matrix_minutes.insert("full".into(), 120);
    let schedules = [
        Schedule {
            family: "smoke".into(),
            platform: Os::Macos,
            host: Some("jarvis".into()),
            hours: 6,
            cloud: false,
            reserved: false,
            cpu_minutes: None,
        },
        Schedule {
            family: "full".into(),
            platform: Os::Linux,
            host: Some("cloud".into()),
            hours: 24,
            cloud: true,
            reserved: false,
            cpu_minutes: None,
        },
    ];
    candidate_round::publish_schedules(&db, &policy, &schedules, start()).unwrap();
    return_host(&db, now);
    assert_eq!(health(&db, now).unwrap(), (false, true));
    policy.family_shares = false;
    candidate_round::publish_schedules(&db, &policy, &schedules, now).unwrap();
    let host = MachineId::new("m-macos").unwrap();
    let claim = Request::Claim {
        master: pin(),
        yielding: None,
    };
    let job = native::apply(&mut db, &host, &claim, now)
        .unwrap()
        .job
        .unwrap();
    assert_eq!(job.due, start());
    let pass = Request::Report {
        family: job.schedule.family,
        platform: job.schedule.platform,
        target: pin(),
        attempt: job.attempt,
        passed: 2,
        total: 2,
        failed: None,
        incomplete: None,
        failures: Vec::new(),
        missing_manifest: false,
        stopped: false,
    };
    native::apply(&mut db, &host, &pass, now).unwrap();
    let offers = nightly::offers(&db, now, -480, &BTreeSet::new()).unwrap();
    let offer = offers.iter().find(|o| o.matrix).unwrap();
    let ticket = TicketId::new("W1234").unwrap();
    nightly::mark(&db, offer, &ticket).unwrap();
    let req = AuditRequest::Nightly { ticket };
    let matrix = work(&mut db, "cloud-a", &req, now)
        .unwrap()
        .assigned
        .unwrap();
    assert_eq!(matrix.max_cpu_s, Some(7200));
    let before = native::active(&db).unwrap();
    assert_eq!(health(&db, now).unwrap(), (false, true));

    repay_audits(&mut db, now);
    policy.family_shares = true;
    candidate_round::publish_schedules(&db, &policy, &schedules, now).unwrap();
    assert_eq!(native::active(&db).unwrap(), before);
    for _ in 0..2 {
        let done = work(&mut db, "cloud-a", &matrix_pass(&matrix, pin()), now).unwrap();
        assert!((done.matrix_cpu_s - 315.).abs() < 1e-8);
    }
    assert!(
        native::active(&db)
            .unwrap()
            .iter()
            .all(|row| row.verified == Some(pin()))
    );
    assert!(native::apply(&mut db, &host, &pass, now).is_err());
    assert!(
        native::apply(&mut db, &host, &claim, now)
            .unwrap()
            .job
            .is_none()
    );
    let remaining = nightly::offers(&db, now, -480, &BTreeSet::new()).unwrap();
    assert!(!remaining.iter().any(|o| o.matrix));
    candidate_round::publish(&db, &Policy::default()).unwrap();
    assert!(native::active(&db).unwrap().is_empty());
    let declined = work(&mut db, "cloud-a", &req, now).unwrap();
    assert!(declined.assigned.is_none() && declined.declined.is_some());
}

/// The first draw kept taking every assignment without reporting a result.
/// A busy host can pay the overdue part of all three balances when later draws
/// run. Neither a preemption nor a failed attempt buys any credit.
#[test]
fn a_stalled_first_draw_cannot_keep_funded_audits_overdue() {
    let mut db = setup();
    for draw in 0..2 {
        let key = ResultKey {
            check: format!("unit:case{draw}").parse().unwrap(),
            hash: InputHash::new("b".repeat(64)).unwrap(),
            platform: None,
        };
        db.execute(
            "INSERT INTO audit_samples(commit_sha,family,platform,result_key,population,draw)
             VALUES (?1,'unit','',?2,2,?3)",
            params![pin().as_str(), serde_json::to_string(&key).unwrap(), draw],
        )
        .unwrap();
    }
    let req = poll(pin());
    work(&mut db, "host", &req, start()).unwrap();
    let now = start().plus_seconds(86_460.);
    for (cpu, stopped) in [(0., false), (3., true), (23., false)] {
        let reply = work(&mut db, "host", &req, now).unwrap();
        assert!(reply.overdue && !reply.healthy);
        assert!((reply.debt_cpu_s - 17_292.).abs() < 1e-6);
        let job = reply.assigned.unwrap();
        assert_eq!(job.omitted.unwrap().check.as_str(), "unit:case0");
        let mut done = finish_run(job.id, cpu, None);
        if let AuditRequest::Finish(report) = &mut done {
            report.stopped = stopped;
        }
        work(&mut db, "host", &done, now).unwrap();
    }
    for lane in Lane::ALL {
        let reply = work(&mut db, "host", &req, now).unwrap();
        assert!(reply.overdue && !reply.healthy);
        let job = reply.assigned.unwrap();
        assert_eq!(job.lane, lane);
        if lane == Lane::Omitted {
            assert_eq!(job.omitted.unwrap().check.as_str(), "unit:case1");
        }
        let done = finish_run(job.id, 20. * lane.share(), Some(Outcome::Pass));
        work(&mut db, "host", &done, now).unwrap();
    }
    let status = work(&mut db, "host", &AuditRequest::Status, now).unwrap();
    assert!(status.healthy && !status.overdue);
    assert_eq!(status.samples, 1);
    assert_eq!(status.recent.executed, 3);
    assert!((status.debt_cpu_s - 17_272.).abs() < 1e-6);
    let retry = work(&mut db, "host", &req, now).unwrap().assigned.unwrap();
    assert_eq!(retry.omitted.unwrap().check.as_str(), "unit:case0");
}
