use super::*;
use ignite_core::tipround::native::Schedule;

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
        after_return.healthy && !after_return.overdue,
        "one overdue online machine must not mark the fleet overdue while a peer is active and healthy: {after_return:?}"
    );
    // Once no healthy peer has polled within the last hour, the overdue online host marks
    // the fleet overdue.
    let stale_peer = later.plus_seconds(3601.);
    return_host(&db, stale_peer);
    let alone = work(&mut db, "m-linux", &AuditRequest::Health, stale_peer).unwrap();
    assert!(
        !alone.healthy && alone.overdue,
        "overdue online machine with no active healthy peer must report overdue: {alone:?}"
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

fn host_and_cloud_schedules() -> [Schedule; 2] {
    [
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
    ]
}

#[test]
fn native_and_cloud_reports_survive_a_returning_hosts_debt_and_repayment() {
    use crate::hub::{candidate_round, tip_coverage::native};
    use ignite_core::ids::MachineId;
    use ignite_core::tipround::{native::Request, shared::Policy};

    let (mut db, now) = offline_with_debt();
    capacity(&db, true);
    let mut policy = Policy::default();
    policy.candidate.enabled = true;
    policy.family_shares = true;
    policy.matrix_minutes.insert("full".into(), 120);
    let schedules = host_and_cloud_schedules();
    candidate_round::publish_schedules(&db, &policy, &schedules, start()).unwrap();
    return_host(&db, now);
    assert_eq!(health(&db, now).unwrap(), (true, false));
    assert!(load(&db, "m-linux").unwrap().overdue(now));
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
        found: 0,
        total: 2,
        failed: None,
        incomplete: None,
        failures: Vec::new(),
        blocked: None,
        missing_manifest: false,
        stopped: false,
        repaired: false,
        cursor: None,
        cpu_ms: 0,
        cleared: Vec::new(),
        finished: false,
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
    assert_eq!(health(&db, now).unwrap(), (true, false));

    repay_audits(&mut db, now);
    assert!(!load(&db, "m-linux").unwrap().overdue(now));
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
