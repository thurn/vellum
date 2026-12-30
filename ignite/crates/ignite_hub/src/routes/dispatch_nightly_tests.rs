//! Nightly tickets through upkeep, fleet dispatch and the audit route.

use super::{hold_provider, set_mix};
use crate::auth::Writer;
use crate::routes::audit_work;
use crate::routes::dispatch::tests::{at, claim_reserved, free, open, post};
use crate::routes::dispatch::{self, CloudWorker, Routing};
use crate::upkeep::Upkeep;
use ignite_core::config::Os;
use ignite_core::explore::{AuditReply, AuditRequest, Audits, Completion};
use ignite_core::fakes::FakeClock;
use ignite_core::fleet::CloudPolicy;
use ignite_core::protocol::Outcome;
use ignite_core::time::Timestamp;
use ignite_core::tipround::{
    native::{Request, Schedule},
    shared::Policy,
};
use ignite_core::traits::Clock;
use ignite_store::hub::{audits, candidate_round, fleet_settings, tickets};
use rusqlite::Connection;
use serde_json::{Value, json};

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
            reserved: false,
            cpu_minutes: None,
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

fn claim_fleet_nightly_ticket(
    db: &mut rusqlite::Connection,
    family: &str,
    now: Timestamp,
) -> String {
    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    let filed = upkeep.pass(db, now).unwrap().tickets_filed;
    let ticket_id = filed
        .into_iter()
        .find(|id| {
            tickets::load(db, id)
                .unwrap()
                .unwrap()
                .title
                .contains(&format!("{family} exploration"))
        })
        .expect("nightly exploration ticket should be filed");
    let mut room = free("m-1", &["local_a"]);
    room["idle_workers"][0]["app"] = json!("third");
    room["families"] = json!([family]);
    let (_, offer) = post(db, "/next", &room, now);
    assert_eq!(offer["ticket"].as_str(), Some(ticket_id.as_str()));
    assert_eq!(
        post(db, "/claims", &claim_reserved(&offer, "local_a"), now).0,
        200
    );
    ticket_id
}

#[test]
fn failed_nightly_exploration_batch_on_fleet_records_discovery_and_files_finding_even_when_master_lags()
 {
    use crate::upkeep::justiciar::MASTER_LAG_SECONDS;
    use ignite_core::ids::{CheckName, Commit, MachineId};
    use ignite_core::protocol::hub::ExplorationFind;

    let now = at(15. * 3600.);
    let pin = "a".repeat(40);
    let mut db = night_with_cloud_on_hold(now, &pin);
    audits::publish(
        &db,
        &Audits {
            persistent_percent: 2.,
            differential_families: vec!["random".into()],
            ..Audits::default()
        },
    )
    .unwrap();
    let ticket_id = claim_fleet_nightly_ticket(&mut db, "random", now);

    let send = |conn: &mut rusqlite::Connection, request: &AuditRequest, at_time: Timestamp| {
        let writer = Writer {
            machine: "m-1".parse().unwrap(),
            actor: "test".into(),
        };
        audit_work::handle(
            conn,
            &writer,
            None,
            &serde_json::to_vec(request).unwrap(),
            at_time,
        )
    };

    let claim = AuditRequest::Nightly {
        ticket: ticket_id.parse().unwrap(),
    };
    let reply = send(&mut db, &claim, now);
    assert_eq!(reply.status, 200);
    let job = serde_json::from_slice::<AuditReply>(&reply.body)
        .unwrap()
        .assigned
        .expect("fleet worker should get a nightly batch");
    assert_eq!(job.family, "random");
    assert_eq!(job.commit.as_str(), pin);

    // Advance promoted_commits AND make master lag past MASTER_LAG_SECONDS before the batch
    // finishes; neither may suppress a finding from an assigned nightly audit.
    let newer = "b".repeat(40);
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params![newer, now.plus_seconds(60.).to_string()],
    )
    .unwrap();
    db.execute(
        "INSERT INTO tickets(id, title, type, status, priority, created_at, updated_at,
                             created_by, landed_at, version)
         VALUES ('LAND1', 'Fix on staging', 'bug', 'closed', 2, ?1, ?1, 'w-1', ?1, 1)",
        [now.plus_seconds(60.).to_string()],
    )
    .unwrap();
    let finish_at = now.plus_seconds(60. + MASTER_LAG_SECONDS + 10.);

    let done = AuditRequest::Finish(Completion {
        id: job.id,
        cpu_s: 120.,
        outcome: Some(Outcome::Fail),
        finds: vec![ExplorationFind {
            check: CheckName::new("random:seed-42").unwrap(),
            machine: MachineId::new("m-1").unwrap(),
            host: "fleet-1".into(),
            commit: Commit::new(&pin).unwrap(),
            replay: "random run random:seed-42".into(),
            output: "assertion failed on seed 42".into(),
            recheck: None,
        }],
        stopped: false,
        report: None,
    });
    assert_eq!(send(&mut db, &done, finish_at).status, 200);

    let outcome: Option<String> = db
        .query_row(
            "SELECT outcome FROM audit_runs WHERE id=?1",
            [job.id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(outcome.as_deref(), Some("fail"));

    let (finding_ticket, family, check_name): (String, String, String) = db
        .query_row(
            "SELECT ticket, family, check_name FROM audit_discoveries",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .expect("failed audit batch must record an audit_discoveries row");
    assert_eq!(family, "random");
    assert_eq!(check_name, "random:seed-42");

    let row = tickets::load(&db, &finding_ticket).unwrap().unwrap();
    assert_eq!(row.title, "Investigate random findings");
    assert!(row.labels.contains(&"found-by:random".to_owned()));
    assert!(row.body.contains("replay: random run random:seed-42"));
    assert!(row.body.contains("assertion failed on seed 42"));
}

fn launcher(db: &mut Connection, path: &str, body: &Value, now: Timestamp) -> Value {
    let request = super::Request {
        method: "POST".into(),
        path: path.into(),
        query: Vec::new(),
        writer: Some(Writer {
            machine: "m-1".parse().unwrap(),
            actor: "test".into(),
        }),
        body: serde_json::to_vec(body).unwrap(),
        headers: Vec::new(),
    };
    let reply = crate::routes::cloud::handle_private(db, &request, now).unwrap();
    assert_eq!(
        reply.status,
        200,
        "{}",
        String::from_utf8_lossy(&reply.body)
    );
    serde_json::from_slice(&reply.body).unwrap()
}

fn cloud_offer(db: &mut Connection, now: Timestamp) -> Value {
    let mut room = free("m-1", &["launcher"]);
    room["cloud"] = json!(true);
    room["explain"] = json!(true);
    post(db, "/next", &room, now).1
}

fn cloud_night(platforms: &str) -> (Connection, CloudWorker, FakeClock) {
    let clock = FakeClock::new(at(15. * 3600.));
    let now = clock.now();
    let mut db = dispatch::cloud_tests::hub_with_cloud();
    let mut settings = fleet_settings::settings(&db).unwrap();
    settings.cloud = Some(CloudPolicy {
        enabled: true,
        max_sessions: 2,
        codex_sessions: 0,
    });
    fleet_settings::put(&mut db, settings.version, settings, "operator", now).unwrap();
    let mut routing = Routing::load(&db).unwrap();
    routing.cloud.as_mut().unwrap().offers.push("gpu".into());
    routing.publish(&db).unwrap();
    let manifest = format!(
        r#"
[family.random]
kind = "exploration"
adapter = "jsonl"
platforms = {platforms}
resources = ["gpu"]
list = "list"
run = "run"
next = "next"
inputs = ["src/**"]
"#
    );
    let manifest =
        ignite_core::manifest::Manifest::from_files(&[("checks.toml".into(), manifest)]).unwrap();
    dispatch::publish_check_families(&db, &manifest).unwrap();
    db.execute(
        "INSERT INTO promoted_commits(commit_sha,prefix_sha,promoted_at) VALUES (?1,?1,?2)",
        rusqlite::params!["a".repeat(40), now.to_string()],
    )
    .unwrap();
    audits::publish(
        &db,
        &Audits {
            persistent_percent: 2.,
            nightly_cloud_cpu_hours: 0.25,
            differential_families: vec!["random".into()],
            ..Audits::default()
        },
    )
    .unwrap();
    let mut upkeep = Upkeep::new(None).unwrap().with_local_offset(|| -480);
    let filed = upkeep.pass(&mut db, now).unwrap().tickets_filed;
    let offer = cloud_offer(&mut db, now);
    let id = filed
        .into_iter()
        .find(|id| {
            tickets::load(&db, id)
                .unwrap()
                .unwrap()
                .metadata
                .contains_key("nightly_audit")
        })
        .unwrap();
    assert_eq!(offer["ticket"], id, "{offer}");
    let session = "cse_01AbCdEfGhIjKlMnOpQrStUv";
    let worker = CloudWorker {
        ticket: id.parse().unwrap(),
        session: session.parse().unwrap(),
        machine: format!("cloud-{session}").parse().unwrap(),
    };
    let launch = launcher(
        &mut db,
        "/cloud/launches",
        &json!({"ticket": worker.ticket, "reservation": offer["code"]}),
        now,
    );
    let registered = launcher(
        &mut db,
        "/cloud/sessions",
        &json!({"ticket": worker.ticket, "session": session, "tier":"light",
               "routine":"nightly", "started_at": now}),
        now,
    );
    assert_eq!(registered["accepted"], true);
    clock.advance(1.);
    assert!(
        ignite_store::hub::cloud_tokens::exchange(
            &mut db,
            launch["code"].as_str().unwrap(),
            clock.now()
        )
        .unwrap()
        .is_some()
    );
    let claim =
        dispatch::claim_for_cloud(&mut db, &worker, "checkout".parse().unwrap(), clock.now());
    assert_eq!(claim.status, 200);
    (db, worker, clock)
}

fn take_back(db: &mut Connection, worker: &CloudWorker, now: Timestamp) {
    let reply = launcher(
        db,
        "/cloud/sessions/release",
        &json!({"ticket":worker.ticket,"session":worker.session,"reason":"turn ended"}),
        now,
    );
    assert_eq!(reply["released"], true);
}

fn batch(
    db: &mut Connection,
    worker: &CloudWorker,
    machine: &str,
    now: Timestamp,
) -> ignite_core::explore::Assignment {
    let writer = Writer {
        machine: machine.parse().unwrap(),
        actor: "test".into(),
    };
    let request = AuditRequest::Nightly {
        ticket: worker.ticket.clone(),
    };
    let cloud = (machine == worker.machine.as_str()).then_some(&worker.ticket);
    let reply = audit_work::handle(
        db,
        &writer,
        cloud,
        &serde_json::to_vec(&request).unwrap(),
        now,
    );
    assert_eq!(reply.status, 200);
    serde_json::from_slice::<AuditReply>(&reply.body)
        .unwrap()
        .assigned
        .unwrap()
}

fn fail_batch(db: &mut Connection, worker: &CloudWorker, id: i64, now: Timestamp) {
    let result = AuditRequest::Finish(Completion {
        id,
        cpu_s: 20.,
        outcome: Some(Outcome::Fail),
        finds: vec![],
        stopped: false,
        report: None,
    });
    audits::work(db, worker.machine.as_str(), &result, now).unwrap();
}

#[test]
fn the_next_capable_fleet_worker_resumes_the_same_night_after_a_cloud_takeback() {
    let (mut db, worker, clock) = cloud_night("\"any\"");
    edit_labels(&mut db, &worker, &["no-provider:codex"], &[], clock.now());
    let first = batch(&mut db, &worker, worker.machine.as_str(), clock.now());
    clock.advance(60.);
    take_back(&mut db, &worker, clock.now());
    assert!(audits::nightly::cloud_available(&db, clock.now()).unwrap());
    let row = tickets::load(&db, worker.ticket.as_str()).unwrap().unwrap();
    assert!(row.labels.iter().any(|label| label == "check:random"));
    assert!(row.labels.iter().any(|label| label == "needs:gpu"));
    assert!(row.labels.iter().any(|label| label == "no-provider:codex"));
    assert_eq!(row.allocation, Some(1000));

    // Both machines run the family, but only m-1 has the GPU.
    let ask = |db: &mut Connection, machine, session| {
        let mut room = free(machine, &[session]);
        room["families"] = json!(["random"]);
        room["explain"] = json!(true);
        post(db, "/next", &room, clock.now()).1
    };
    let incapable = ask(&mut db, "m-2", "local_b");
    assert!(incapable["ticket"].is_null(), "{incapable}");
    let offer = ask(&mut db, "m-1", "local_a");
    assert_eq!(offer["ticket"], worker.ticket.as_str(), "{offer}");
    assert_eq!(
        post(
            &mut db,
            "/claims",
            &claim_reserved(&offer, "local_a"),
            clock.now()
        )
        .0,
        200
    );
    let next = batch(&mut db, &worker, "m-1", clock.now());
    assert_ne!(first.id, next.id);
    assert_eq!(first.ticket, next.ticket);
    assert_eq!(first.expires, next.expires);
    assert_eq!(first.max_cpu_s, Some(900));
    assert_eq!(first.max_cpu_s, next.max_cpu_s);

    // The claim abandoned the old run. A late report cannot charge it again.
    clock.advance(1.);
    fail_batch(&mut db, &worker, first.id, clock.now());
    let counts: (u32, u32, u32, f64) = db
        .query_row(
            "SELECT count(*),sum(stopped),count(outcome),spent_s FROM audit_runs
         JOIN audit_nights USING(ticket) WHERE ticket=?1",
            [worker.ticket.as_str()],
            |r| r.try_into(),
        )
        .unwrap();
    assert_eq!(counts, (2, 1, 0, 0.));
}

#[test]
fn a_night_taken_back_before_assignment_can_still_retry_in_the_cloud() {
    let (mut db, worker, clock) = cloud_night("[\"linux\"]");
    take_back(&mut db, &worker, clock.now());
    let row = tickets::load(&db, worker.ticket.as_str()).unwrap().unwrap();
    assert_eq!(row.needs_os, Some(Os::Linux));
    assert!(!row.labels.iter().any(|label| label == "machine:cloud"));
    let offer = cloud_offer(&mut db, clock.now());
    assert_eq!(offer["ticket"], worker.ticket.as_str(), "{offer}");
}

#[test]
fn a_failed_audit_result_keeps_the_cloud_pin_even_without_a_command_record() {
    let (mut db, worker, clock) = cloud_night("\"any\"");
    let first = batch(&mut db, &worker, worker.machine.as_str(), clock.now());
    fail_batch(&mut db, &worker, first.id, clock.now());
    batch(&mut db, &worker, worker.machine.as_str(), clock.now());
    take_back(&mut db, &worker, clock.now());
    let row = tickets::load(&db, worker.ticket.as_str()).unwrap().unwrap();
    assert!(row.labels.iter().any(|label| label == "machine:cloud"));
}

#[test]
fn a_stale_observation_and_a_voluntary_continuation_keep_the_cloud_pin() {
    let (mut db, worker, clock) = cloud_night("\"any\"");
    let mut seen = dispatch::cloud_status(&db, clock.now())
        .unwrap()
        .unwrap()
        .sessions
        .pop()
        .unwrap();
    seen.since = seen.since.plus_seconds(-1.);
    let reply = launcher(
        &mut db,
        "/cloud/sessions/release",
        &json!({"ticket":worker.ticket,"session":worker.session,"reason":"turn ended","observed":seen}),
        clock.now(),
    );
    assert_eq!(reply["released"], false);
    let continued = ignite_core::protocol::cloud::CloudRelease {
        reason: "turn ended".into(),
        needs: None,
        files: vec![],
        cause: ignite_core::protocol::hub::ReleaseCause::GaveUp,
        hold: None,
        restoration_refused: false,
        incompatible: None,
    };
    assert_eq!(
        dispatch::release_for_cloud(&mut db, &worker, continued, None, clock.now()).status,
        200
    );
    let row = tickets::load(&db, worker.ticket.as_str()).unwrap().unwrap();
    assert!(row.labels.iter().any(|label| label == "machine:cloud"));
}

#[test]
fn an_expired_unfunded_or_matrix_allocation_keeps_its_routing() {
    for change in ["expired", "spent_s = limit_s", "matrix = 1"] {
        let (mut db, worker, clock) = cloud_night("\"any\"");
        if change == "expired" {
            clock.advance(9. * 3600.);
        } else {
            db.execute(
                &format!("UPDATE audit_nights SET {change} WHERE ticket = ?1"),
                [worker.ticket.as_str()],
            )
            .unwrap();
        }
        take_back(&mut db, &worker, clock.now());
        let row = tickets::load(&db, worker.ticket.as_str()).unwrap().unwrap();
        assert!(
            row.labels.iter().any(|label| label == "machine:cloud"),
            "{change}"
        );
    }
}

fn edit_labels(
    db: &mut Connection,
    worker: &CloudWorker,
    add: &[&str],
    remove: &[&str],
    now: Timestamp,
) {
    use ignite_store::hub::batch::{self, BatchOutcome};
    let request = serde_json::from_value(json!({"ops":[{
        "op":"update", "id":worker.ticket, "add_labels":add, "remove_labels":remove
    }]}))
    .unwrap();
    let outcome = batch::apply(db, &request, "operator", "m-1", now).unwrap();
    assert!(matches!(outcome, BatchOutcome::Applied(_)));
}

#[test]
fn an_operator_can_pin_the_night_back_to_the_cloud() {
    let (mut db, worker, clock) = cloud_night("\"any\"");
    edit_labels(&mut db, &worker, &[], &["machine:cloud"], clock.now());
    edit_labels(&mut db, &worker, &["machine:cloud"], &[], clock.now());
    take_back(&mut db, &worker, clock.now());
    let row = tickets::load(&db, worker.ticket.as_str()).unwrap().unwrap();
    assert!(row.labels.iter().any(|label| label == "machine:cloud"));
}
