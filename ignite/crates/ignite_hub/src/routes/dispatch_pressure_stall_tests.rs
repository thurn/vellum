use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{BatchRequest, Operation, TicketFields, TicketType};
use ignite_store::hub;
use rusqlite::Connection;
use serde_json::json;

use super::super::tests::{Parent, file_under};
use super::{ask_with_cores, at, claim, claim_builds, classify, file, open, post, register, start};

fn create(conn: &mut Connection, fields: TicketFields, parent: Option<&str>) -> TicketId {
    let hub::batch::BatchOutcome::Applied(reply) = hub::batch::apply(
        conn,
        &BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Create {
                request_key: None,
                fields,
                parent: parent.map(str::to_owned),
                deps: Vec::new(),
            }],
        },
        "tester",
        "",
        start(),
    )
    .unwrap() else {
        panic!("create conflicted");
    };
    reply.results[0].id.clone()
}

#[test]
fn top_epic_p0_uses_the_reserved_slot_while_ordinary_work_leaves_it_free() {
    let mut conn = open();
    register(&mut conn);
    let epic = create(
        &mut conn,
        TicketFields {
            title: Some("Top epic".into()),
            ticket_type: Some(TicketType::Epic),
            workers: Some(Some(1000)),
            ..TicketFields::default()
        },
        None,
    );
    let top_p0 = create(
        &mut conn,
        TicketFields {
            title: Some("Top P0".into()),
            priority: Some(0),
            body: Some("Edit `app/src/main.rs`".into()),
            ..TicketFields::default()
        },
        Some(epic.as_str()),
    );
    let ord1 = create(
        &mut conn,
        TicketFields {
            title: Some("Ord 1".into()),
            body: Some("Edit `app/src/main.rs`".into()),
            ..TicketFields::default()
        },
        None,
    );
    let ord2 = create(
        &mut conn,
        TicketFields {
            title: Some("Ord 2".into()),
            body: Some("Edit `app/src/main.rs`".into()),
            ..TicketFields::default()
        },
        None,
    );
    let incident = create(
        &mut conn,
        TicketFields {
            title: Some("Incident".into()),
            labels: Some(vec!["incident".into()]),
            body: Some("Edit `app/src/main.rs`".into()),
            ..TicketFields::default()
        },
        None,
    );
    let mut inc_claim = claim(incident.as_str(), "remote_a");
    inc_claim["machine"] = json!("m-2");
    assert_eq!(post(&mut conn, "/claims", &inc_claim, at(1.0)).0, 200);
    assert_eq!(
        post(
            &mut conn,
            "/claims",
            &claim(ord1.as_str(), "local_a"),
            at(2.0)
        )
        .0,
        200
    );
    let pressure = DispatchPressure {
        build_slots: 6,
        build_slots_free: 5,
        slot_holders: [ord1].into_iter().collect(),
        ..DispatchPressure::default()
    };
    let reserved = ask_with_cores(&mut conn, "local_b", &pressure, 10.0, Some(6.0));
    assert_eq!(reserved["ticket"], top_p0.as_str(), "{reserved}");
    assert!(
        hub::tickets::comments(&conn, top_p0.as_str())
            .unwrap()
            .iter()
            .any(|c| c
                .text
                .contains("Used the reserved stall build slot on jarvis"))
    );
    let waiting = ask_with_cores(&mut conn, "local_c", &pressure, 11.0, Some(6.0));
    let reason = waiting["nothing"].as_str().unwrap();
    assert!(
        reason.contains(ord2.as_str())
            && reason.contains("1 slot reserved while master is held back"),
        "{reason}"
    );
}

#[test]
fn a_regression_takes_the_reserved_slot_at_the_build_limit_and_reports_it() {
    let mut conn = open();
    register(&mut conn);
    let ids = file(
        &mut conn,
        &[
            ("one", &[], &[]),
            ("two", &[], &[]),
            ("three", &[], &[]),
            ("fix", &["regression"], &[]),
        ],
    );
    for id in &ids {
        classify(&conn, id, 0.25, "Edit `app/src/main.rs`");
    }
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state) VALUES ('unit:one', ?1, 'bbbb', 'aaaa', 'open')",
        [ids[3].as_str()],
    )
    .unwrap();
    let pressure = claim_builds(&mut conn, &ids[..2]);
    let reserved = ask_with_cores(&mut conn, "local_c", &pressure, 10.0, Some(6.0));
    assert_eq!(reserved["ticket"], ids[3].as_str(), "{reserved}");
    let comments = hub::tickets::comments(&conn, ids[3].as_str()).unwrap();
    assert!(
        comments.iter().any(|c| c
            .text
            .contains("Used the reserved stall build slot on jarvis")),
        "{comments:?}"
    );
    let waiting = ask_with_cores(&mut conn, "local_d", &pressure, 11.0, Some(6.0));
    assert!(
        waiting["nothing"]
            .as_str()
            .unwrap()
            .contains("1 slot reserved while master is held back"),
        "{waiting}"
    );
}

/// Four build claims on an eleven-core host leave the fifth handoff reserved for an incident
/// already being handled elsewhere. The verifier depends on the follow-up through a real edge.
fn rollout() -> (Connection, DispatchPressure, TicketId, TicketId) {
    let mut conn = open();
    register(&mut conn);
    let builds = file(
        &mut conn,
        &[
            ("one", &[], &[]),
            ("two", &[], &[]),
            ("three", &[], &[]),
            ("four", &[], &[]),
            ("incident", &["incident"], &[]),
        ],
    );
    for id in &builds {
        classify(&conn, id, 0.25, "Edit `app/src/main.rs`");
    }
    let pressure = claim_builds(&mut conn, &builds[..4]);
    let mut remote = claim(builds[4].as_str(), "remote_a");
    remote["machine"] = json!("m-2");
    assert_eq!(post(&mut conn, "/claims", &remote, at(4.0)).0, 200);

    let (epic, ids) = file_under(
        &mut conn,
        Parent::Epic(Some(5000)),
        &[("follow-up", &[], &[]), ("verify", &[], &[0])],
    );
    let [follow_up, verify] = ids.try_into().unwrap();
    classify(&conn, &follow_up, 0.25, "Edit `app/src/main.rs`");
    conn.execute(
        "UPDATE tickets SET priority = 0, allocation = 300,
         metadata = json_object('verifies_acceptance', ?2) WHERE id = ?1",
        [verify.as_str(), epic.unwrap().as_str()],
    )
    .unwrap();
    (conn, pressure, follow_up, verify)
}

/// Compare the next start reported by a heartbeat with the actual reservation.
fn report_and_ask(
    conn: &mut Connection,
    pressure: &DispatchPressure,
    seconds: f64,
    cores: u32,
) -> serde_json::Value {
    let beat = json!({"machine": "m-1", "version": "d97ed0e", "workers": [], "sample": {
        "pressure": pressure, "reclaimable": null, "cpu_percent": null, "queued_cores": 0,
        "swap_used_mb": null, "idle_workers": 1,
        "room": {"start": 1, "providers": [{"name": "claude", "tiers": ["high", "light"]}]},
        "free_ticket_trees": 1, "admit_cores": cores, "draining": false, "shared_failure": null,
    }});
    let (status, reply) = post(conn, "/machines/heartbeat", &beat, at(seconds));
    assert_eq!(status, 200, "{reply}");
    let report = hub::machine_snapshots::latest(conn, "m-1")
        .unwrap()
        .unwrap();
    let reply = ask_with_cores(
        conn,
        "local_next",
        pressure,
        seconds,
        Some(f64::from(cores)),
    );
    if let Some(reason) = reply["nothing"].as_str() {
        assert_eq!(report.start_reason.as_deref(), Some(reason), "{report:?}");
    } else {
        assert_eq!(report.start_block, None, "{report:?}");
        assert_eq!(reply["ticket"], json!(report.next_ticket), "{reply}");
    }
    reply
}

#[test]
fn a_verification_blocker_can_borrow_the_fifth_slot_only_after_pacing() {
    let (mut conn, mut pressure, follow_up, _) = rollout();
    pressure.build_slots_free = 1;
    let paced = report_and_ask(&mut conn, &pressure, 152.0, 11);
    let reason = paced["nothing"].as_str().unwrap();
    assert!(
        reason.contains("handoff in 1 s") && !reason.contains("reserved"),
        "{reason}"
    );
    pressure.recovery_seconds = 30;
    let recovery = report_and_ask(&mut conn, &pressure, 153.0, 11);
    assert!(
        recovery["nothing"]
            .as_str()
            .unwrap()
            .contains("healthy build queue")
    );
    pressure.recovery_seconds = 0;
    let reply = report_and_ask(&mut conn, &pressure, 154.0, 11);
    assert_eq!(reply["ticket"], follow_up.as_str(), "{reply}");
    assert_ne!(reply["master_blocker"], true);
    assert!(
        hub::tickets::comments(&conn, follow_up.as_str())
            .unwrap()
            .iter()
            .any(|c| c.text.contains(
                "Used the reserved stall build slot on jarvis (4 build tickets held, limit 5"
            ))
    );
}

#[test]
fn an_incident_in_a_lower_weight_group_gets_the_reserve_before_a_verification_blocker() {
    let (mut conn, pressure, _, _) = rollout();
    let recovery = file(&mut conn, &[("repair", &["incident"], &[])]);
    classify(&conn, &recovery[0], 0.25, "Edit `app/src/main.rs`");
    let reply = report_and_ask(&mut conn, &pressure, 160.0, 11);
    assert_eq!(reply["ticket"], recovery[0].as_str(), "{reply}");
}

#[test]
fn a_verification_blocker_still_needs_a_free_slot_and_shared_cores() {
    let (mut conn, mut pressure, _, _) = rollout();
    let full = report_and_ask(&mut conn, &pressure, 160.0, 9);
    assert!(
        full["nothing"]
            .as_str()
            .unwrap()
            .contains("4 build tickets held, limit 4")
    );
    pressure.build_slots_free = 0;
    let full = report_and_ask(&mut conn, &pressure, 161.0, 11);
    assert!(
        full["nothing"]
            .as_str()
            .unwrap()
            .contains("no slot available")
    );
}

#[test]
fn only_a_live_top_epic_p0_acceptance_dependency_can_borrow_the_reserve() {
    for change in [
        "UPDATE tickets SET status = 'closed' WHERE id = ?1",
        "UPDATE tickets SET metadata = '{}' WHERE id = ?1",
        "UPDATE tickets SET allocation = 200 WHERE id = ?1",
        "UPDATE tickets SET workers = 1 WHERE id = (SELECT parent FROM tickets WHERE id = ?1)",
    ] {
        let (mut conn, pressure, _, verify) = rollout();
        conn.execute(change, [verify.as_str()]).unwrap();
        let reply = report_and_ask(&mut conn, &pressure, 160.0, 11);
        assert!(
            reply["nothing"]
                .as_str()
                .is_some_and(|reason| reason.contains("1 slot reserved")),
            "{change}: {reply}"
        );
    }
}

#[test]
fn a_related_p2_in_the_top_epic_cannot_borrow_the_reserve() {
    let (mut conn, pressure, _, verify) = rollout();
    conn.execute(
        "UPDATE tickets SET status = 'in_progress' WHERE id = ?1",
        [verify.as_str()],
    )
    .unwrap();
    conn.execute(
        "UPDATE edges SET kind = 'related' WHERE src = ?1",
        [verify.as_str()],
    )
    .unwrap();
    let reply = report_and_ask(&mut conn, &pressure, 160.0, 11);
    assert!(
        reply["nothing"]
            .as_str()
            .is_some_and(|reason| reason.contains("1 slot reserved")),
        "{reply}"
    );
}

#[test]
fn a_nightly_audit_alone_does_not_lend_its_reserve() {
    let (mut conn, pressure, _, _) = rollout();
    // The incident and its automatically filed postmortem both hold master back.
    conn.execute(
        "UPDATE tickets SET labels = '[]' WHERE EXISTS
         (SELECT 1 FROM json_each(tickets.labels) WHERE value = 'incident')",
        [],
    )
    .unwrap();
    create(
        &mut conn,
        TicketFields {
            title: Some("nightly audit".into()),
            metadata: Some([("nightly_audit".into(), json!(true))].into()),
            labels: Some(vec!["needs:person".into()]),
            ..TicketFields::default()
        },
        None,
    );
    let reply = report_and_ask(&mut conn, &pressure, 160.0, 11);
    assert!(
        reply["nothing"]
            .as_str()
            .is_some_and(|reason| reason.contains("1 slot reserved")),
        "{reply}"
    );
}

#[test]
fn a_verification_blocker_needs_worker_room_and_memory() {
    let (mut conn, pressure, follow_up, _) = rollout();
    let mut ask = super::free("m-1", &[]);
    ask["admit_cores"] = json!(11);
    ask["pressure"] = json!(pressure);
    ask["explain"] = json!(true);
    ask["room"] = json!({"start": 0, "providers": [{"name": "claude", "tiers": ["high"]}]});
    let (_, full) = post(&mut conn, "/next", &ask, at(160.0));
    assert!(
        full["nothing"]
            .as_str()
            .is_some_and(|s| s.contains("room to start")),
        "{full}"
    );
    ask["room"]["start"] = json!(1);
    ask["room"]["memory_pressed"] = json!(true);
    let (_, pressed) = post(&mut conn, "/next", &ask, at(161.0));
    assert!(
        pressed["nothing"]
            .as_str()
            .is_some_and(|s| s.contains("memory pressure")),
        "{pressed}"
    );
    ask["room"]["memory_pressed"] = json!(false);
    let (_, reply) = post(&mut conn, "/next", &ask, at(162.0));
    assert_eq!(reply["ticket"], follow_up.as_str(), "{reply}");
}
