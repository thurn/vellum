//! A host's overdue Linux sweep offered to the cloud while no fleet Linux machine is active.

use crate::auth::Writer;
use crate::routes::audit_work;
use crate::routes::dispatch::Routing;
use crate::routes::dispatch::tests::{at, open};
use crate::upkeep::Upkeep;
use ignite_core::config::Os;
use ignite_core::explore::{AuditReply, AuditRequest, Audits, Completion, Lane};
use ignite_core::fleet::CloudPolicy;
use ignite_core::ids::TicketId;
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::MachineRegister;
use ignite_core::protocol::tickets::{BatchRequest, Operation};
use ignite_core::tipround::native::{Request, Schedule};
use ignite_core::tipround::shared::Policy;
use ignite_store::hub::batch;
use ignite_store::hub::{audits, candidate_round, fleet, fleet_settings, tip_coverage};
use serde_json::json;

const PORTABLE: &str = "client-windows-build";
const BENCH: &str = "client-frame-counts";

/// The rescue tickets upkeep has filed, by family.
fn rescues(db: &rusqlite::Connection) -> Vec<(String, String)> {
    db.prepare(
        "SELECT json_extract(metadata, '$.native_rescue.family'), id FROM tickets
         WHERE json_extract(metadata, '$.native_rescue') IS NOT NULL ORDER BY id",
    )
    .unwrap()
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
    .unwrap()
    .collect::<rusqlite::Result<_>>()
    .unwrap()
}

/// A hub whose one Linux machine, cygnus, registered at the start and then went silent. The
/// cloud is on and offers only `oracle`, and cygnus is scheduled to sweep a family that holds
/// no resource and one that holds its `bench-vm`, daily from the start.
fn cygnus_gone_silent() -> rusqlite::Connection {
    let mut db = open();
    let start = at(0.);
    // The only fleet Linux machine registers once and then goes silent.
    cygnus_seen(&db, start);
    let mut settings = fleet_settings::settings(&db).unwrap();
    settings.cloud = Some(CloudPolicy {
        enabled: true,
        max_sessions: 2,
        codex_sessions: 0,
    });
    fleet_settings::put(&mut db, settings.version, settings, "operator", start).unwrap();
    audits::publish(
        &db,
        &Audits {
            persistent_percent: 2.,
            ..Audits::default()
        },
    )
    .unwrap();
    let cloud = serde_json::from_value(json!({
        "launcher": "jarvis",
        "environment": "env",
        "repository": "https://example.com/repository",
        "launch_tier": "haiku",
        "offers": ["oracle"],
        "skips": {"native-android": "no Android SDK in a container"},
    }))
    .unwrap();
    Routing {
        cloud: Some(cloud),
        ..Routing::default()
    }
    .publish(&db)
    .unwrap();
    db.execute(
        "INSERT INTO meta(key,value) VALUES ('finding_routes',?1)",
        [json!({
            PORTABLE: {"platforms": ["linux", "windows"], "resources": []},
            BENCH: {"platforms": ["linux", "macos"], "resources": ["bench-vm"]},
        })
        .to_string()],
    )
    .unwrap();
    let mut policy = Policy::default();
    policy.candidate.enabled = true;
    let schedules = [PORTABLE, BENCH].map(|family| Schedule {
        family: family.into(),
        platform: Os::Linux,
        host: Some("cygnus".into()),
        hours: 24,
        cloud: false,
        reserved: false,
        cpu_minutes: None,
    });
    candidate_round::publish_schedules(&db, &policy, &schedules, start).unwrap();
    db
}

/// Cygnus registers, which counts as a heartbeat at `now`.
fn cygnus_seen(db: &rusqlite::Connection, now: ignite_core::time::Timestamp) {
    fleet::register(
        db,
        &MachineRegister {
            machine: "m-cygnus".parse().unwrap(),
            name: "cygnus".into(),
            os: Os::Linux,
            cores: 16,
            memory_mb: 65_536,
            families: Vec::new(),
            version: String::new(),
        },
        now,
    )
    .unwrap();
}

/// Closes `id` as an operator would at `now`.
fn close(db: &mut rusqlite::Connection, id: &str, now: ignite_core::time::Timestamp) {
    let request = BatchRequest {
        preconditions: Vec::new(),
        ops: vec![Operation::Close {
            id: id.to_owned(),
            reason: "a fleet linux machine is active again".into(),
            include_ready: false,
        }],
    };
    batch::apply(db, &request, "operator", "m-1", now).unwrap();
}

/// On 2026-12-18 the rescue of an overdue sweep closed because cygnus was active again. Cygnus
/// ran the sweep for one turn and was switched off before it finished, and upkeep offered the
/// cloud nothing more, because it filed one rescue per deadline.
#[test]
fn a_sweep_the_host_took_back_and_left_unfinished_goes_to_the_cloud_again() {
    let mut db = cygnus_gone_silent();
    let noon = at(2. * 86_400. + 6. * 3600.);
    let pin = "a".repeat(40);
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params![pin, noon.to_string()],
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    upkeep.pass(&mut db, noon).unwrap();
    let first = rescues(&db);
    assert_eq!(first.len(), 1);

    // The rescue closes without a pass, and the host has not run the sweep since: upkeep does
    // not file the same deadline's rescue again.
    close(&mut db, &first[0].1, noon.plus_seconds(60.));
    upkeep.pass(&mut db, noon.plus_seconds(120.)).unwrap();
    assert_eq!(rescues(&db), first);

    // Cygnus comes back and takes a turn on the sweep, then goes silent again.
    let back = noon.plus_seconds(600.);
    cygnus_seen(&db, back);
    let turn = tip_coverage::native::apply(
        &mut db,
        &"m-cygnus".parse().unwrap(),
        &Request::Claim {
            master: pin.parse().unwrap(),
            yielding: None,
        },
        back,
    )
    .unwrap();
    assert_eq!(
        turn.job.map(|job| job.schedule.family),
        Some(PORTABLE.to_owned()),
        "the host takes the overdue sweep back"
    );
    upkeep.pass(&mut db, back.plus_seconds(60.)).unwrap();
    assert_eq!(
        rescues(&db),
        first,
        "nothing is offered while cygnus is active"
    );

    let gone = back.plus_seconds(fleet_settings::ONLINE_SECONDS + 60.);
    upkeep.pass(&mut db, gone).unwrap();
    let again = rescues(&db);
    assert_eq!(again.len(), 2, "the sweep goes to the cloud again");
    assert_eq!(again[1].0, PORTABLE);
    upkeep.pass(&mut db, gone.plus_seconds(60.)).unwrap();
    assert_eq!(rescues(&db), again);
}

#[test]
fn an_overdue_linux_sweep_goes_to_the_cloud_in_the_daytime_unless_it_needs_a_host_resource() {
    let mut db = cygnus_gone_silent();
    // The test's day starts at 6 AM Pacific, so this is noon two days later, outside the
    // nightly lane's 9 PM to 6 AM window. Both sweeps are more than a day overdue.
    let noon = at(2. * 86_400. + 6. * 3600.);
    let pin = "a".repeat(40);
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params![pin, noon.to_string()],
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    upkeep.pass(&mut db, noon).unwrap();
    let filed = rescues(&db);
    assert_eq!(
        filed
            .iter()
            .map(|(family, _)| family.as_str())
            .collect::<Vec<_>>(),
        [PORTABLE],
        "only the family that holds no host resource is offered"
    );
    let ticket: TicketId = filed[0].1.parse().unwrap();
    // Another pass files nothing more.
    upkeep.pass(&mut db, noon.plus_seconds(60.)).unwrap();
    assert_eq!(rescues(&db).len(), 1);

    // The cloud session working the ticket leases the sweep on the verified master.
    let send = |db: &mut rusqlite::Connection, request: &AuditRequest, now| {
        let writer = Writer {
            machine: "cloud-s1".parse().unwrap(),
            actor: "s1".into(),
        };
        let reply = audit_work::handle(
            db,
            &writer,
            Some(&ticket),
            &serde_json::to_vec(request).unwrap(),
            now,
        );
        assert_eq!(reply.status, 200);
        serde_json::from_slice::<AuditReply>(&reply.body).unwrap()
    };
    let claim = AuditRequest::Nightly {
        ticket: ticket.clone(),
    };
    let leased = noon.plus_seconds(120.);
    let reply = send(&mut db, &claim, leased);
    assert_eq!(reply.declined, None);
    let job = reply.assigned.expect("the cloud leases the overdue sweep");
    assert_eq!((job.family.as_str(), job.lane), (PORTABLE, Lane::Matrix));
    assert_eq!(job.commit.as_str(), pin);
    let matrix = job.matrix.unwrap();
    assert_eq!(matrix.schedule.host.as_deref(), Some("cygnus"));

    // Its pass is the host's coverage, so the sweep is no longer overdue and the ticket's next
    // claim finds nothing left to do.
    let done = AuditRequest::Finish(Completion {
        id: job.id,
        cpu_s: 600.,
        outcome: Some(Outcome::Pass),
        finds: Vec::new(),
        stopped: false,
        report: Some(Request::Report {
            family: PORTABLE.into(),
            platform: Os::Linux,
            target: matrix.target.clone().unwrap(),
            attempt: matrix.attempt,
            passed: 3,
            found: 0,
            total: 3,
            failed: None,
            incomplete: None,
            failures: Vec::new(),
            blocked: None,
            missing_manifest: false,
            stopped: false,
            repaired: false,
        }),
    });
    let finished = leased.plus_seconds(1800.);
    send(&mut db, &done, finished);
    let row = tip_coverage::native::active(&db)
        .unwrap()
        .into_iter()
        .find(|row| row.schedule.family == PORTABLE)
        .unwrap();
    assert_eq!(row.verified, matrix.target);
    assert!(!row.repair(finished));
    let reply = send(&mut db, &claim, finished.plus_seconds(1.));
    assert!(reply.assigned.is_none() && reply.declined.is_none());
}

/// On 2026-12-18 a cloud session's lease on a rescued sweep ran out without a report, and a
/// later turn on the sweep replaced its attempt. Each later claim on the rescue ticket first
/// ends the old run, whose interruption the hub refused as a report on a replaced lease, so the
/// claim answered 500 and the old run stayed open for every session that tried.
#[test]
fn a_claim_ends_an_old_run_whose_lease_was_replaced_and_leases_again() {
    let mut db = cygnus_gone_silent();
    let noon = at(2. * 86_400. + 6. * 3600.);
    let pin = "a".repeat(40);
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params![pin, noon.to_string()],
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    upkeep.pass(&mut db, noon).unwrap();
    let ticket: TicketId = rescues(&db)[0].1.parse().unwrap();
    let claim = serde_json::to_vec(&AuditRequest::Nightly {
        ticket: ticket.clone(),
    })
    .unwrap();
    let writer = Writer {
        machine: "cloud-s1".parse().unwrap(),
        actor: "s1".into(),
    };
    let send = |db: &mut rusqlite::Connection, now| {
        let reply = audit_work::handle(db, &writer, Some(&ticket), &claim, now);
        assert_eq!(
            reply.status,
            200,
            "{}",
            String::from_utf8_lossy(&reply.body)
        );
        serde_json::from_slice::<AuditReply>(&reply.body).unwrap()
    };
    let first = send(&mut db, noon)
        .assigned
        .expect("the cloud leases the sweep");
    let old = first.matrix.unwrap().attempt;

    // The lease runs out without a report, and cygnus returns long enough to take a turn on
    // the sweep, which replaces the lease's attempt, then goes silent again.
    let back = noon.plus_seconds(audits::rescue::LEASE_S + 60.);
    cygnus_seen(&db, back);
    let turn = tip_coverage::native::apply(
        &mut db,
        &"m-cygnus".parse().unwrap(),
        &Request::Claim {
            master: pin.parse().unwrap(),
            yielding: None,
        },
        back,
    )
    .unwrap()
    .job
    .expect("the host takes a turn on the sweep");
    assert_ne!(turn.attempt, old);

    let gone = back.plus_seconds(fleet_settings::ONLINE_SECONDS + 60.);
    let reply = send(&mut db, gone);
    let finished: bool = db
        .query_row(
            "SELECT finished_at IS NOT NULL FROM audit_runs WHERE id=?1",
            [first.id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(finished, "the claim ends the old run");
    assert!(
        reply.assigned.is_some() || reply.declined.is_some(),
        "the claim answers with a lease or a reason"
    );
}

/// When a cloud rescue is interrupted and then yields because the fleet host came back online,
/// abandoning its open run must release the lease without marking the sweep stalled, so the
/// host resumes it urgently on the same pin instead of dropping behind other due sweeps.
#[test]
fn an_interrupted_rescue_yields_to_returning_host_without_stalling_or_repinning() {
    let mut db = cygnus_gone_silent();
    let noon = at(2. * 86_400. + 6. * 3600.);
    let pin = "a".repeat(40);
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params![pin, noon.to_string()],
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    upkeep.pass(&mut db, noon).unwrap();
    let ticket: TicketId = rescues(&db)[0].1.parse().unwrap();
    let claim = serde_json::to_vec(&AuditRequest::Nightly {
        ticket: ticket.clone(),
    })
    .unwrap();
    let writer = Writer {
        machine: "cloud-s1".parse().unwrap(),
        actor: "s1".into(),
    };
    let send = |db: &mut rusqlite::Connection, now| {
        let reply = audit_work::handle(db, &writer, Some(&ticket), &claim, now);
        assert_eq!(
            reply.status,
            200,
            "{}",
            String::from_utf8_lossy(&reply.body)
        );
        serde_json::from_slice::<AuditReply>(&reply.body).unwrap()
    };
    let first = send(&mut db, noon)
        .assigned
        .expect("the cloud leases the sweep");

    // Two hours later, after the cloud command was stopped without a report, cygnus is back
    // online and master has moved on.
    let back = noon.plus_seconds(audits::rescue::LEASE_S);
    let newer = "b".repeat(40);
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params![newer, back.to_string()],
    )
    .unwrap();
    cygnus_seen(&db, back);
    let reply = send(&mut db, back);
    assert!(reply.declined.is_some(), "the cloud yields to cygnus");

    let finished: bool = db
        .query_row(
            "SELECT finished_at IS NOT NULL FROM audit_runs WHERE id=?1",
            [first.id],
            |r| r.get(0),
        )
        .unwrap();
    assert!(finished, "yielding abandons the open rescue run");

    let row = tip_coverage::native::active(&db)
        .unwrap()
        .into_iter()
        .find(|r| r.schedule.family == PORTABLE)
        .unwrap();
    assert_eq!(row.attempt, 0, "the lease is released");
    assert!(
        !row.stalled,
        "an interrupted rescue does not stall the sweep"
    );
    assert!(row.urgent(back), "the overdue sweep keeps urgent priority");
    assert_eq!(
        row.target.as_ref().map(ignite_core::ids::Commit::as_str),
        Some(pin.as_str())
    );

    let resume = back.plus_seconds(ignite_core::tipround::native::RETRY_S);
    let turn = tip_coverage::native::apply(
        &mut db,
        &"m-cygnus".parse().unwrap(),
        &Request::Claim {
            master: newer.parse().unwrap(),
            yielding: Some(BENCH.into()),
        },
        resume,
    )
    .unwrap()
    .job
    .expect("cygnus resumes the rescued sweep");
    assert_eq!(turn.schedule.family, PORTABLE);
    assert_eq!(
        turn.target.as_ref().map(ignite_core::ids::Commit::as_str),
        Some(pin.as_str())
    );
}
