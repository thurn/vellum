use ignite_core::config::{Candidate, Os};
use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{BatchRequest, Operation, TicketFields, TicketType};
use ignite_core::tipround::shared::Policy;
use ignite_core::tipround::shared::train::{Phase, Pin, Record, Settings, TrainId, VERSION};
use ignite_store::hub::{self, train::repairs};
use rusqlite::{Connection, TransactionBehavior};
use serde_json::json;

use super::super::tests::{Parent, file_under};
use super::{
    ask_with_cores, at, claim, claim_builds, classify, file, free, open, post, register, release,
    start,
};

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

/// Seen on 2026-12-16: a justiciar ticket filed with `fallback` was pinned by its worker to
/// cygnus, the only machine that could do its work, while cygnus was set `off` and silent.
/// Dispatch gave it to jarvis through the reserved stall build slot anyway. A pin added by hand
/// holds on every slot, so jarvis neither takes the ticket nor keeps a slot free for it, and its
/// ordinary work waits only for the usual build limit. The same
/// pin left by upkeep, as a filing's origin pin is, still falls back once cygnus is silent.
#[test]
fn a_hand_pinned_blocker_waits_for_its_off_machine_while_a_stall_slot_is_free_elsewhere() {
    use ignite_core::fleet::MachineState;

    for (actor, falls_back) in [("cli-claude-a", false), ("ignite-upkeep", true)] {
        let mut conn = open();
        register(&mut conn);
        let cygnus = json!({"machine": "m-2", "name": "cygnus", "os": "macos", "cores": 8,
                            "memory_mb": 16384, "families": [], "version": "v"});
        assert_eq!(
            post(&mut conn, "/machines/register", &cygnus, start()).0,
            200
        );
        let mut settings = hub::fleet_settings::settings(&conn).unwrap();
        let version = settings.version;
        settings
            .machines
            .entry("cygnus".to_owned())
            .or_default()
            .state = MachineState::Off;
        hub::fleet_settings::put(&mut conn, version, settings, "operator", at(1.0)).unwrap();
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
        let fix = ids[3].as_str();
        conn.execute(
            "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
             VALUES ('unit:one', ?1, 'bbbb', 'aaaa', 'open')",
            [fix],
        )
        .unwrap();
        conn.execute("UPDATE tickets SET fallback = 1 WHERE id = ?1", [fix])
            .unwrap();
        let pin = BatchRequest {
            preconditions: Vec::new(),
            ops: vec![Operation::Update {
                id: fix.to_owned(),
                set: None,
                add_labels: vec!["machine:cygnus".to_owned()],
                remove_labels: Vec::new(),
                set_meta: std::collections::BTreeMap::new(),
                unset_meta: Vec::new(),
            }],
        };
        hub::batch::apply(&mut conn, &pin, actor, "", at(2.0)).unwrap();
        let pressure = claim_builds(&mut conn, &ids[..2]);
        // Half an hour after cygnus last reported, the hub no longer counts it as heard from.
        let reply = ask_with_cores(&mut conn, "local_c", &pressure, 1900.0, Some(6.0));
        if falls_back {
            assert_reserved(&conn, &ids[3], &reply);
        } else {
            let reason = reply["nothing"].as_str().unwrap();
            assert!(
                reason.contains("2 build tickets held, limit 2") && !reason.contains("reserved"),
                "{reason}"
            );
            assert!(
                hub::tickets::comments(&conn, fix)
                    .unwrap()
                    .iter()
                    .all(|c| !c.text.contains("stall build slot"))
            );
        }
    }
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

fn last_slot_queue(train: bool) -> (Connection, DispatchPressure) {
    let mut conn = open();
    register(&mut conn);
    if train {
        conn.execute(
            "UPDATE machines SET train_version=?1 WHERE id='m-1'",
            [VERSION],
        )
        .unwrap();
        hub::candidate_round::publish(
            &conn,
            &Policy {
                candidate: Candidate {
                    enabled: true,
                    canonical_hosts: [(Os::Macos, "jarvis".into())].into(),
                    ..Candidate::default()
                },
                train_version: Some(VERSION),
                train: Some(Settings {
                    reference: "refs/builds/cut".into(),
                    interval_hours: 6,
                    defer_after_minutes: 120,
                    switch_off_unattributed: false,
                    repair_after_verdicts: false,
                    repair_silent_minutes: 0,
                    deadline_minutes: 0,
                    helpers: Vec::new(),
                }),
                ..Policy::default()
            },
        )
        .unwrap();
    }
    let pressure = DispatchPressure {
        build_slots: 6,
        build_slots_free: 1,
        ..DispatchPressure::default()
    };
    (conn, pressure)
}

fn build(conn: &mut Connection, title: &str, labels: &[&str]) -> TicketId {
    let id = file(conn, &[(title, labels, &[])]).remove(0);
    classify(conn, &id, 0.25, "Edit `app/src/main.rs`");
    id
}

fn staging_regression(conn: &mut Connection) -> TicketId {
    let id = build(conn, "Repair staging", &["regression"]);
    conn.execute(
        "INSERT INTO regressions (check_name, ticket, first_bad, last_good, state)
         VALUES ('unit:one', ?1, 'bbbb', 'aaaa', 'open')",
        [id.as_str()],
    )
    .unwrap();
    id
}

fn assert_reserved(conn: &Connection, id: &TicketId, reply: &serde_json::Value) {
    assert_eq!(reply["ticket"], id.as_str(), "{reply}");
    assert!(
        hub::tickets::comments(conn, id.as_str())
            .unwrap()
            .iter()
            .any(|c| c
                .text
                .contains("Used the reserved stall build slot on jarvis"))
    );
}

#[test]
fn a_staffed_staging_regression_leaves_the_last_slot_free_until_release() {
    let (mut conn, pressure) = last_slot_queue(true);
    let repair = staging_regression(&mut conn);
    let work = build(&mut conn, "Feature", &[]);
    let mut remote = claim(repair.as_str(), "remote_a");
    remote["machine"] = json!("m-2");
    assert_eq!(post(&mut conn, "/claims", &remote, at(1.0)).0, 200);
    let reply = report_and_ask(&mut conn, &pressure, 2.0, 6);
    assert_eq!(reply["ticket"], work.as_str(), "{reply}");

    // The local feature now occupies the last slot even before its worker claims it.
    build(&mut conn, "Second feature", &[]);
    let full = ask_with_cores(&mut conn, "local_b", &pressure, 2.5, Some(6.0));
    assert!(
        full["nothing"]
            .as_str()
            .unwrap()
            .contains("no slot available"),
        "{full}"
    );

    let mut give_back = release(repair.as_str(), "remote_a");
    give_back["machine"] = json!("m-2");
    assert_eq!(post(&mut conn, "/release", &give_back, at(3.0)).0, 200);
    let mut next = free("m-3", &["remote_b"]);
    next["pressure"] = json!(pressure);
    let (_, reply) = post(&mut conn, "/next", &next, at(4.0));
    assert_eq!(reply["ticket"], repair.as_str(), "{reply}");
    assert_eq!(reply["master_blocker"], true);
}

#[test]
fn a_staging_hold_releases_the_slot_only_in_train_mode() {
    for train in [false, true] {
        let (mut conn, pressure) = last_slot_queue(train);
        let repair = staging_regression(&mut conn);
        let work = build(&mut conn, "Feature", &[]);
        assert_eq!(
            post(
                &mut conn,
                "/claims",
                &claim(repair.as_str(), "local_a"),
                start()
            )
            .0,
            200
        );
        let mut hold = release(repair.as_str(), "local_a");
        hold["hold"] = json!({"until": at(900.0)});
        assert_eq!(post(&mut conn, "/release", &hold, at(1.0)).0, 200);
        let reply = report_and_ask(&mut conn, &pressure, 2.0, 6);
        if train {
            assert_eq!(reply["ticket"], work.as_str(), "{reply}");
        } else {
            assert!(
                reply["nothing"]
                    .as_str()
                    .unwrap()
                    .contains("1 slot reserved"),
                "{reply}"
            );
        }
        // The feature reservation has also expired. The regression still goes first.
        let reply = report_and_ask(&mut conn, &pressure, 901.0, 6);
        assert_reserved(&conn, &repair, &reply);
    }
}

fn train_repair(conn: &mut Connection) -> TicketId {
    let id = build(conn, "Repair the release", &[repairs::LABEL]);
    let pin = Pin {
        train: TrainId(1),
        generation: 1,
        head: "bbbb".parse().unwrap(),
    };
    let record = Record {
        pin: pin.clone(),
        expected_master: "aaaa".parse().unwrap(),
        cutoff: start(),
        cut: pin.head.clone(),
        started_at: start(),
        phase: Phase::Repairing,
        blocked: None,
        verification_blocks: std::collections::BTreeMap::new(),
        broken_build: None,
        first_failure_at: Some(start()),
        defer_at: Some(at(7200.0)),
        escalate_at: at(21600.0),
        exclusion_conflict: None,
        owed: Vec::new(),
        retired: false,
    };
    let tx = conn
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    tx.execute(
        "INSERT INTO train_records(id,record_json) VALUES (1,?1)",
        [json!(record).to_string()],
    )
    .unwrap();
    repairs::save(
        &tx,
        pin.train,
        &id,
        &repairs::Repair {
            cause: repairs::Cause::Unattributed,
            landing: None,
            original_authors: std::collections::BTreeMap::new(),
            evidence: vec![repairs::Sighting {
                pin,
                platform: Os::Macos,
                result: Some(ignite_core::protocol::hub::ResultKey {
                    check: "unit:release".parse().unwrap(),
                    hash: "a".repeat(64).parse().unwrap(),
                    platform: Some(Os::Macos),
                }),
                attribution: None,
                infrastructure: None,
                no_verdict: false,
                listing_output: None,
            }],
            staging_since: None,
        },
    )
    .unwrap();
    tx.commit().unwrap();
    id
}

#[test]
fn a_new_train_failure_takes_the_last_slot_only_while_it_needs_a_worker() {
    let (mut conn, pressure) = last_slot_queue(true);
    let work = build(&mut conn, "Feature", &[]);
    let repair = train_repair(&mut conn);
    let (_, offer) = post(&mut conn, "/next", &free("m-2", &["remote_a"]), at(1.0));
    assert_eq!(offer["ticket"], repair.as_str(), "{offer}");
    let reply = report_and_ask(&mut conn, &pressure, 2.0, 6);
    assert_eq!(reply["ticket"], work.as_str(), "{reply}");

    let after_expiry = hub::fleet::RESERVATION_SECONDS + 3.0;
    let reply = report_and_ask(&mut conn, &pressure, after_expiry, 6);
    assert_reserved(&conn, &repair, &reply);
    assert_eq!(reply["master_blocker"], true);
}

/// Seen on 2026-12-23: a shed freed a slot on jarvis for a train's repair, but jarvis still held
/// 6 build tickets against a limit of 5, so dispatch refused the repair there.
#[test]
fn a_new_train_repair_takes_the_reserved_slot_at_once_on_a_machine_over_its_build_limit() {
    let (mut conn, mut pressure) = last_slot_queue(true);
    for n in 0..4 {
        let id = build(&mut conn, &format!("Held {n}"), &[]);
        let body = claim(id.as_str(), &format!("local_{n}"));
        assert_eq!(post(&mut conn, "/claims", &body, at(1.0)).0, 200);
        pressure.slot_holders.insert(id);
    }
    build(&mut conn, "Feature", &[]);
    let repair = train_repair(&mut conn);
    // Six shared cores allow 2 build tickets, and the machine holds 4.
    let reply = report_and_ask(&mut conn, &pressure, 2.0, 6);
    assert_reserved(&conn, &repair, &reply);
}

#[test]
fn a_new_incident_can_use_the_last_slot_despite_a_deferred_regression() {
    let (mut conn, pressure) = last_slot_queue(true);
    let repair = staging_regression(&mut conn);
    conn.execute(
        "UPDATE tickets SET defer_until=?1 WHERE id=?2",
        [at(900.0).to_string(), repair.to_string()],
    )
    .unwrap();
    build(&mut conn, "Feature", &[]);
    let incident = build(&mut conn, "Restore service", &["incident"]);
    let reply = report_and_ask(&mut conn, &pressure, 2.0, 6);
    assert_reserved(&conn, &incident, &reply);
}

#[test]
fn a_landings_freeze_still_reserves_for_its_recovery_worker() {
    use ignite_core::protocol::emergency::{Emergency, EmergencyScope};

    let (mut conn, pressure) = last_slot_queue(true);
    build(&mut conn, "Feature", &[]);
    let recovery = build(&mut conn, "Restore landings", &["justiciar"]);
    hub::emergency::impose(
        &conn,
        &Emergency {
            ticket: recovery.clone(),
            machine: "hub".parse().unwrap(),
            session: "ignite-upkeep".parse().unwrap(),
            declared_at: start(),
            renewed_at: start(),
            scope: EmergencyScope::Landings,
            allowed: Vec::new(),
            until_master_holds: None,
        },
    )
    .unwrap();
    let reply = report_and_ask(&mut conn, &pressure, 2.0, 6);
    assert_reserved(&conn, &recovery, &reply);
}

#[test]
fn the_train_keeps_the_nightly_reserve_even_when_dispatch_cannot_offer_the_audit() {
    let (mut conn, pressure) = last_slot_queue(true);
    build(&mut conn, "Feature", &[]);
    let audit = build(&mut conn, "Nightly audit", &["needs:person"]);
    conn.execute(
        "UPDATE tickets SET metadata=json_object('nightly_audit',1) WHERE id=?1",
        [audit.as_str()],
    )
    .unwrap();
    let reply = report_and_ask(&mut conn, &pressure, 2.0, 6);
    assert!(
        reply["nothing"]
            .as_str()
            .unwrap()
            .contains("1 slot reserved"),
        "{reply}"
    );
}
