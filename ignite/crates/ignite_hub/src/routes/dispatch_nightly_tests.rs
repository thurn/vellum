//! Nightly tickets through upkeep, fleet dispatch and the audit route.

use super::{hold_provider, set_mix};
use crate::auth::Writer;
use crate::routes::audit_work;
use crate::routes::dispatch::tests::{at, claim_reserved, free, open, post};
use crate::upkeep::Upkeep;
use ignite_core::config::Os;
use ignite_core::explore::{AuditReply, AuditRequest, Audits, Completion};
use ignite_core::fleet::CloudPolicy;
use ignite_core::protocol::Outcome;
use ignite_core::time::Timestamp;
use ignite_core::tipround::{
    native::{Request, Schedule},
    shared::Policy,
};
use ignite_store::hub::{audits, candidate_round, fleet_settings, tickets};
use serde_json::json;

fn night_with_cloud_on_hold(now: Timestamp, pin: &str) -> rusqlite::Connection {
    let mut db = open();
    set_mix(&mut db, [1, 1, 1], true);
    let mut settings = fleet_settings::settings(&db).unwrap();
    settings.cloud = Some(CloudPolicy {
        enabled: true,
        max_sessions: 2,
        codex_sessions: 2,
    });
    fleet_settings::put(&mut db, settings.version, settings, "operator", now).unwrap();
    for provider in ["claude", "codex"] {
        hold_provider(&db, provider, "Weekly · all models", at(48. * 3600.));
    }
    assert!(!audits::nightly::cloud_available(&db, now).unwrap());
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params![pin, now.to_string()],
    )
    .unwrap();
    audits::publish(
        &db,
        &Audits {
            persistent_percent: 2.,
            ..Audits::default()
        },
    )
    .unwrap();
    let mut policy = Policy::default();
    policy.candidate.enabled = true;
    let schedules = ["full", "missed"].map(|family| {
        policy.matrix_minutes.insert(family.into(), 120);
        Schedule {
            family: family.into(),
            platform: Os::Linux,
            host: None,
            hours: 24,
            cloud: true,
        }
    });
    candidate_round::publish_schedules(&db, &policy, &schedules, now).unwrap();
    db
}

#[test]
fn held_cloud_providers_leave_the_fleet_one_ticket_per_matrix_and_report_the_missed_one() {
    let now = at(15. * 3600.);
    let pin = "a".repeat(40);
    let mut db = night_with_cloud_on_hold(now, &pin);
    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    let filed = upkeep.pass(&mut db, now).unwrap().tickets_filed;
    assert_eq!(filed.len(), 2);
    for id in &filed {
        let row = tickets::load(&db, id).unwrap().unwrap();
        assert!(!row.labels.iter().any(|label| label.starts_with("machine:")));
        assert!(row.body.contains("ignite audit --nightly"));
    }
    let mut room = free("m-1", &["local_a"]);
    room["idle_workers"][0]["app"] = json!("third");
    room["families"] = json!(["full"]);
    let (_, offer) = post(&mut db, "/next", &room, now);
    let id = offer["ticket"].as_str().expect("the fleet can run full");
    assert!(filed.iter().any(|t| t == id));
    let claim = AuditRequest::Nightly {
        ticket: id.parse().unwrap(),
    };
    let send = |conn: &mut rusqlite::Connection, machine: &str, request: &AuditRequest| {
        let writer = Writer {
            machine: machine.parse().unwrap(),
            actor: "test".into(),
        };
        audit_work::handle(
            conn,
            &writer,
            None,
            &serde_json::to_vec(request).unwrap(),
            now,
        )
    };
    assert_eq!(send(&mut db, "m-1", &claim).status, 403);
    assert_eq!(
        post(&mut db, "/claims", &claim_reserved(&offer, "local_a"), now).0,
        200
    );
    assert_eq!(send(&mut db, "m-2", &claim).status, 403);
    let reply = send(&mut db, "m-1", &claim);
    let job = serde_json::from_slice::<AuditReply>(&reply.body)
        .unwrap()
        .assigned
        .unwrap();
    assert_eq!(job.family, "full");
    assert_eq!(job.commit.as_str(), pin);
    assert_eq!(job.max_cpu_s, Some(7200));
    let matrix = job.matrix.unwrap();
    let done = AuditRequest::Finish(Completion {
        id: job.id,
        cpu_s: 315.,
        outcome: Some(Outcome::Pass),
        finds: Vec::new(),
        stopped: false,
        report: Some(Request::Report {
            family: job.family,
            platform: matrix.schedule.platform,
            target: job.commit,
            attempt: matrix.attempt,
            passed: 2,
            total: 2,
            failed: None,
            incomplete: None,
            missing_manifest: false,
        }),
    });
    assert_eq!(send(&mut db, "m-2", &done).status, 403);
    assert_eq!(send(&mut db, "m-1", &done).status, 200);
    assert!((audits::nightly::status(&db).unwrap().0 - 315.).abs() < 1e-8);
    let after = now.plus_seconds(9. * 3600.);
    assert!(!audits::nightly::cloud_available(&db, after).unwrap());
    let repairs = upkeep.pass(&mut db, after).unwrap().tickets_filed;
    let titles: Vec<_> = repairs
        .iter()
        .map(|id| tickets::load(&db, id).unwrap().unwrap().title)
        .filter(|title| title.contains("went unverified"))
        .collect();
    assert_eq!(titles, ["Nightly missed audit went unverified"]);
}

fn seed_p2_epic(db: &mut rusqlite::Connection, now: Timestamp, count: usize) -> Vec<String> {
    use ignite_core::protocol::tickets::{BatchRequest, Operation, TicketFields, TicketType};
    use ignite_store::hub::batch;

    let batch::BatchOutcome::Applied(epic_reply) = batch::apply(
        db,
        &BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Create {
                request_key: None,
                fields: TicketFields {
                    title: Some("Busy epic".into()),
                    ticket_type: Some(TicketType::Epic),
                    workers: Some(Some(5000)),
                    ..TicketFields::default()
                },
                parent: None,
                deps: Vec::new(),
            }],
        },
        "tester",
        "",
        now,
    )
    .unwrap() else {
        panic!("epic create failed");
    };
    let epic = epic_reply.results[0].id.to_string();
    let p2_ops: Vec<Operation> = (0..count)
        .map(|i| Operation::Create {
            request_key: None,
            fields: TicketFields {
                title: Some(format!("P2 work {i}")),
                priority: Some(2),
                body: Some(format!("Edit `app/src/work_{i}.rs`")),
                ..TicketFields::default()
            },
            parent: Some(epic.clone()),
            deps: Vec::new(),
        })
        .collect();
    let batch::BatchOutcome::Applied(p2_reply) = batch::apply(
        db,
        &BatchRequest {
            preconditions: Vec::new(),
            ops: p2_ops,
        },
        "tester",
        "",
        now,
    )
    .unwrap() else {
        panic!("p2 create failed");
    };
    p2_reply
        .results
        .into_iter()
        .map(|r| r.id.to_string())
        .collect()
}

#[test]
fn nightly_audit_is_claimed_ahead_of_a_full_fleet_queue_of_p2_epic_tickets() {
    use ignite_core::dispatch_pressure::DispatchPressure;

    let now = at(15. * 3600.);
    let pin = "a".repeat(40);
    let mut db = night_with_cloud_on_hold(now, &pin);
    let p2_ids = seed_p2_epic(&mut db, now, 4);

    // Claim the first P2 ticket on m-1, leaving one build slot before m-1's limit of 2 (6 cores).
    assert_eq!(
        post(
            &mut db,
            "/claims",
            &json!({
                "machine": "m-1",
                "session": "local_busy",
                "ticket": p2_ids[0],
                "tree": "tree-01",
            }),
            now,
        )
        .0,
        200
    );

    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    let filed = upkeep.pass(&mut db, now).unwrap().tickets_filed;
    assert_eq!(filed.len(), 2);
    for id in &filed {
        let row = tickets::load(&db, id).unwrap().unwrap();
        assert_eq!(row.allocation, Some(1000));
    }

    let pressure = DispatchPressure {
        build_slots: 6,
        build_slots_free: 5,
        slot_holders: [p2_ids[0].parse().unwrap()].into_iter().collect(),
        ..DispatchPressure::default()
    };
    let mut room = free("m-1", &["local_a"]);
    room["idle_workers"][0]["app"] = json!("third");
    room["admit_cores"] = json!(6.0);
    room["pressure"] = serde_json::to_value(&pressure).unwrap();
    room["families"] = json!(["full"]);
    let (status, offer) = post(&mut db, "/next", &room, now);
    assert_eq!(status, 200, "{offer}");
    let offered = offer["ticket"].as_str().expect("audit should be offered");
    assert!(
        filed.iter().any(|id| id == offered),
        "expected nightly audit, got {offered} ({offer})"
    );
    assert_eq!(
        post(&mut db, "/claims", &claim_reserved(&offer, "local_a"), now).0,
        200
    );
}
