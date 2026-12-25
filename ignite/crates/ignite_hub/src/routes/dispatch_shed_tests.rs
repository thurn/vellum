//! What a heartbeat's reply says about the machine's build tickets, and how an order to shed
//! and a finished shed reach the hub (see `ignite_core::protocol::hub::shed`).

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::protocol::hub::stop::StopOrder;
use ignite_core::protocol::tickets::Status;
use ignite_store::hub::{fleet, fleet_settings, tickets};

use super::tests::{at, claim, file, open, post, register, release};

/// A heartbeat with a sample from a machine with 6 shared cores, a limit of 2 build tickets.
fn sampled_beat() -> Value {
    let pressure = DispatchPressure {
        build_slots: 6,
        build_slots_free: 6,
        ..DispatchPressure::default()
    };
    json!({"machine": "m-1", "version": "d97ed0e", "workers": [], "sample": {
        "pressure": pressure, "reclaimable": null, "cpu_percent": null, "queued_cores": 0,
        "swap_used_mb": null, "idle_workers": 0, "room": {"start": 0, "providers": []},
        "free_ticket_trees": 0, "admit_cores": 6, "draining": false, "shared_failure": null,
    }})
}

fn beat(conn: &mut Connection, body: &Value, seconds: f64) -> Value {
    let (status, reply) = post(conn, "/machines/heartbeat", body, at(seconds));
    assert_eq!(status, 200, "{reply}");
    reply
}

#[test]
fn a_sampled_heartbeat_reports_both_tickets_held_by_one_desktop_session() {
    let mut conn = open();
    register(&mut conn);
    let ids = file(
        &mut conn,
        &[
            ("one", &[], &[]),
            ("two", &[], &[]),
            ("fix", &["justiciar"], &[]),
        ],
    );
    for (n, (id, session)) in ids
        .iter()
        .zip(["local_a", "local_a", "local_c"])
        .enumerate()
    {
        let mut body = claim(id.as_str(), session);
        body["tree"] = json!(format!("tree-{n}"));
        let (status, reply) = post(&mut conn, "/claims", &body, at(n as f64));
        assert_eq!(status, 200, "{reply}");
    }

    let reply = beat(&mut conn, &sampled_beat(), 10.0);

    let held = &reply["build_tickets"];
    assert_eq!(held["limit"], 2, "{reply}");
    let tickets: Vec<&str> = held["tickets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|held| held["ticket"].as_str().unwrap())
        .collect();
    assert_eq!(tickets, [ids[2].as_str(), ids[1].as_str(), ids[0].as_str()]);
    assert_eq!(held["tickets"][0]["master_blocker"], true);
    assert_eq!(held["tickets"][1]["session"], "local_a");
    assert_eq!(held["tickets"][2]["session"], "local_a");
    let plain = json!({"machine": "m-1", "version": "d97ed0e", "workers": []});
    assert!(beat(&mut conn, &plain, 11.0).get("build_tickets").is_none());

    let mut body = release(ids[1].as_str(), "local_a");
    body["cause"] = json!("shed");
    body["branch"] = json!(format!("saved/{}", ids[1]));
    assert_eq!(post(&mut conn, "/release", &body, at(12.0)).0, 200);
    let reply = beat(&mut conn, &sampled_beat(), 13.0);
    let held = reply["build_tickets"]["tickets"].as_array().unwrap();
    assert_eq!(held.len(), 2, "{reply}");
    assert_eq!(held[1]["ticket"], ids[0].as_str());
    assert_eq!(held[1]["session"], "local_a");
    let shed = ignite_store::hub::tickets::load(&conn, ids[1].as_str())
        .unwrap()
        .unwrap();
    assert_eq!(shed.status, ignite_core::protocol::tickets::Status::Open);
    assert_eq!(shed.metadata["saved_branch"], body["branch"]);
}

#[test]
fn a_cli_session_can_retry_its_claim_but_cannot_take_a_second_ticket() {
    let mut conn = open();
    register(&mut conn);
    let ids = file(&mut conn, &[("one", &[], &[]), ("two", &[], &[])]);
    let session = "cli-codex-00000001";
    let first = claim(ids[0].as_str(), session);
    let second = claim(ids[1].as_str(), session);
    let adhoc =
        json!({"summary": "new work", "machine": "m-1", "session": session, "tree": "tree-02"});

    for (body, status) in [(&first, 200), (&first, 200), (&second, 409), (&adhoc, 409)] {
        assert_eq!(post(&mut conn, "/claims", body, at(1.0)).0, status);
    }
    assert_eq!(
        post(
            &mut conn,
            "/release",
            &release(ids[0].as_str(), session),
            at(2.0)
        )
        .0,
        200
    );
    assert_eq!(post(&mut conn, "/claims", &second, at(3.0)).0, 200);
}

#[test]
fn an_order_rides_the_next_sampled_heartbeat_once_and_a_shed_is_a_fleet_change() {
    let mut conn = open();
    register(&mut conn);
    let order = json!({"machine": "jarvis", "to": 1, "by": "cli-claude-incident"});
    assert_eq!(post(&mut conn, "/shed", &order, at(1.0)).0, 200);
    let unknown = json!({"machine": "nowhere", "by": "the operator"});
    assert_eq!(post(&mut conn, "/shed", &unknown, at(1.0)).0, 404);

    let plain = json!({"machine": "m-1", "version": "d97ed0e", "workers": []});
    assert!(
        beat(&mut conn, &plain, 2.0).get("shed").is_none(),
        "only with a sample"
    );
    assert_eq!(beat(&mut conn, &sampled_beat(), 3.0)["shed"], order);
    assert!(
        beat(&mut conn, &sampled_beat(), 4.0).get("shed").is_none(),
        "delivered once"
    );

    let done = json!({"machine": "m-1", "summary": "shed T1: held 3 of limit 2 build tickets"});
    assert_eq!(post(&mut conn, "/shed/done", &done, at(5.0)).0, 200);
    let changes = fleet_settings::changes(&conn, 1).unwrap();
    assert_eq!(changes[0].actor, "jarvis");
    assert_eq!(
        changes[0].summary,
        "shed T1: held 3 of limit 2 build tickets"
    );
}

#[test]
fn a_stop_rides_the_next_heartbeat_of_the_machine_holding_the_ticket_once() {
    let mut conn = open();
    register(&mut conn);
    let ids = file(&mut conn, &[("wrong model", &[], &[])]);
    let id = ids[0].as_str();
    assert_eq!(
        post(&mut conn, "/claims", &claim(id, "local_a"), at(1.0)).0,
        200
    );
    let order = |session: &str| json!({"ticket": id, "session": session, "reason": "wrong model", "by": "the operator"});
    assert_eq!(
        post(&mut conn, "/stop", &order("local_b"), at(2.0)).0,
        409,
        "another session does not hold it"
    );
    assert_eq!(post(&mut conn, "/stop", &order("local_a"), at(2.0)).0, 200);

    let plain = json!({"machine": "m-1", "version": "d97ed0e", "workers": []});
    let ticket = tickets::load(&conn, id).unwrap().unwrap();
    let mut expected = order("local_a");
    expected["claim"] = json!({"version": ticket.version, "tree": ticket.tree});
    assert_eq!(
        beat(&mut conn, &plain, 3.0)["stops"],
        json!([expected]),
        "any heartbeat carries it, with or without a sample"
    );
    assert!(
        beat(&mut conn, &plain, 4.0).get("stops").is_none(),
        "delivered once"
    );
}

#[test]
fn a_targeted_stop_without_a_lease_reopens_the_claim_and_keeps_its_branch() {
    let mut conn = open();
    register(&mut conn);
    let ids = file(&mut conn, &[("orphan", &[], &[]), ("other work", &[], &[])]);
    let orphan = ids[0].as_str();
    let other = ids[1].as_str();
    let owner = "cli-codex-00000001";
    let coworker = "cli-codex-00000002";
    let branch = format!("saved/{orphan}");
    let mut saved = release(orphan, owner);
    saved["branch"] = json!(branch);
    let mut other_claim = claim(other, coworker);
    other_claim["tree"] = json!("tree-02");
    for (path, body) in [
        ("/claims", claim(orphan, owner)),
        ("/release", saved),
        ("/claims", claim(orphan, owner)),
        ("/claims", other_claim),
    ] {
        let (status, reply) = post(&mut conn, path, &body, at(1.0));
        assert_eq!(status, 200, "{reply}");
    }

    let order = json!({
        "ticket": orphan, "session": owner, "reason": "lost lease", "by": "incident commander",
        "discard": true,
    });
    assert_eq!(post(&mut conn, "/stop", &order, at(2.0)).0, 200);
    let report = json!({"machine": "m-1", "version": "d97ed0e", "workers": [
        {"session": owner, "app": "codex", "role": "worker", "state": "stalled", "ticket": orphan},
        {"session": coworker, "app": "codex", "role": "worker", "state": "working", "ticket": other},
    ]});
    let reply = beat(&mut conn, &report, 3.0);
    let delivered: StopOrder = serde_json::from_value(reply["stops"][0].clone()).unwrap();
    let mut missing = json!({
        "machine": "m-2",
        "ticket": delivered.ticket,
        "session": delivered.session,
        "reason": delivered.orphan_comment(),
        "cause": "stopped",
        "recovery": delivered.claim,
    });
    assert_eq!(
        post(&mut conn, "/release/recover", &missing, at(4.0)).0,
        409
    );
    missing["machine"] = json!("m-1");
    let (status, reply) = post(&mut conn, "/release/recover", &missing, at(4.0));
    assert_eq!(status, 200, "{reply}");

    let reopened = tickets::load(&conn, orphan).unwrap().unwrap();
    assert_eq!(reopened.status, Status::Open);
    assert_eq!(reopened.assignee, None);
    assert_eq!(reopened.session, None);
    assert_eq!(reopened.machine, None);
    assert_eq!(reopened.tree, None);
    assert_eq!(reopened.claimed_at, None);
    assert_eq!(reopened.metadata["saved_branch"], branch);
    assert!(tickets::ready(&conn, at(5.0)).unwrap().contains(&ids[0]));
    let comments = tickets::comments(&conn, orphan).unwrap();
    let comment = &comments.last().unwrap().text;
    assert!(comment.contains("Stopped by incident commander: lost lease"));
    assert!(comment.contains("Any existing saved branch was kept"));
    let other_ticket = tickets::load(&conn, other).unwrap().unwrap();
    assert_eq!(other_ticket.status, Status::InProgress);
    assert_eq!(other_ticket.assignee.as_deref(), Some(coworker));
    let workers = fleet::workers(&conn, "m-1").unwrap();
    assert_eq!(workers[0].session, owner);
    assert_eq!(workers[0].ticket, None);
    assert_eq!(workers[0].state, "idle");
    assert_eq!(workers[1].session, coworker);
    assert_eq!(workers[1].ticket.as_deref(), Some(other));
    assert_eq!(workers[1].state, "working");

    // A delayed report cannot release a replacement, even when it reuses the session and tree.
    let (status, replacement) = post(&mut conn, "/claims", &claim(orphan, owner), at(5.0));
    assert_eq!(status, 200, "{replacement}");
    assert_eq!(replacement["saved_branch"], branch);
    assert_eq!(
        post(&mut conn, "/release/recover", &missing, at(6.0)).0,
        409
    );
    let still_held = tickets::load(&conn, orphan).unwrap().unwrap();
    assert_eq!(still_held.status, Status::InProgress);
    assert_eq!(json!(still_held.version), replacement["ticket"]["version"]);
}

#[test]
fn stall_shed_candidates_counts_light_tickets_that_hold_build_slots() {
    let mut conn = open();
    register(&mut conn);
    let ids = file(&mut conn, &[("build", &[], &[]), ("docs", &[], &[])]);
    conn.execute(
        "UPDATE tickets SET cores = 1.0, body = 'Edit `app/src/main.rs`' WHERE id = ?1",
        [ids[0].as_str()],
    )
    .unwrap();
    conn.execute(
        "UPDATE tickets SET cores = 0.1, body = 'Edit `docs/guide.md`' WHERE id = ?1",
        [ids[1].as_str()],
    )
    .unwrap();
    for (n, (id, session)) in ids
        .iter()
        .zip(["cli-claude-00000001", "cli-claude-00000002"])
        .enumerate()
    {
        let mut body = claim(id.as_str(), session);
        body["tree"] = json!(format!("tree-0{n}"));
        assert_eq!(post(&mut conn, "/claims", &body, at(n as f64)).0, 200);
    }
    let pressure = DispatchPressure {
        build_slots: 6,
        build_slots_free: 4,
        slot_holders: [ids[0].clone(), ids[1].clone()].into(),
        ..DispatchPressure::default()
    };
    let capacity = ignite_core::capacity::CapacityReport {
        admit_cores: 6.0,
        free_cores: 6.0,
        worker_room: 2,
        slot_holders: [ids[0].clone(), ids[1].clone()].into(),
        ..ignite_core::capacity::CapacityReport::default()
    };
    let sample = json!({
        "machine": "m-1", "version": "d97ed0e", "workers": [],
        "capacity": capacity,
        "sample": {
            "pressure": pressure, "reclaimable": null, "cpu_percent": null, "queued_cores": 0,
            "swap_used_mb": null, "idle_workers": 0, "room": {"start": 0, "providers": []},
            "free_ticket_trees": 0, "admit_cores": 6, "draining": false, "shared_failure": null,
        }
    });
    let reply = beat(&mut conn, &sample, 10.0);
    let holdings_count = reply["build_tickets"]["tickets"].as_array().unwrap().len();
    assert_eq!(holdings_count, 2, "{reply}");

    let candidates = super::stall_shed_candidates(&conn, "m-1", false, false, at(11.0))
        .unwrap()
        .expect("both build-slot holders are sheddable");
    assert_eq!(candidates.held_count, 2);
    assert_eq!(candidates.victims, [ids[1].clone(), ids[0].clone()]);
}

#[test]
fn stored_admit_cores_enforces_the_build_limit_on_next_and_lane_handoffs() {
    use super::tests::{free, landed};

    let mut conn = open();
    register(&mut conn);
    let ids = file(
        &mut conn,
        &[
            ("one", &[], &[]),
            ("two", &[], &[]),
            ("three", &[], &[]),
            ("lane-first", &["lane:x"], &[]),
            ("lane-second", &["lane:x"], &[3]),
        ],
    );
    for id in [&ids[0], &ids[1], &ids[2], &ids[4]] {
        conn.execute(
            "UPDATE tickets SET cores = 1.0, body = 'Edit `app/src/main.rs`' WHERE id = ?1",
            [id.as_str()],
        )
        .unwrap();
    }
    conn.execute(
        "UPDATE tickets SET cores = 0.1, body = 'Edit `docs/guide.md`' WHERE id = ?1",
        [ids[3].as_str()],
    )
    .unwrap();
    // Report 6 admit cores (build limit 2) via heartbeat capacity report.
    let mut sample = sampled_beat();
    sample["capacity"] = json!(ignite_core::capacity::CapacityReport {
        admit_cores: 6.0,
        free_cores: 6.0,
        worker_room: 3,
        ..ignite_core::capacity::CapacityReport::default()
    });
    beat(&mut conn, &sample, 1.0);
    for (n, (id, session)) in [&ids[0], &ids[1], &ids[3]]
        .into_iter()
        .zip(["local_a", "local_b", "local_lane"])
        .enumerate()
    {
        let mut body = claim(id.as_str(), session);
        body["tree"] = json!(format!("tree-0{n}"));
        assert_eq!(post(&mut conn, "/claims", &body, at(2.0 + n as f64)).0, 200);
    }
    let pressure = DispatchPressure {
        build_slots: 6,
        build_slots_free: 4,
        ..DispatchPressure::default()
    };
    // POST /next without admit_cores or shared_cores still enforces the stored limit of 2.
    let mut ask = free("m-1", &["local_c"]);
    ask["pressure"] = json!(pressure);
    ask["explain"] = json!(true);
    let (status, reply) = post(&mut conn, "/next", &ask, at(10.0));
    assert_eq!(status, 200, "{reply}");
    assert!(
        reply["nothing"]
            .as_str()
            .unwrap()
            .contains("2 build tickets held, limit 2"),
        "{reply}"
    );
    // POST /landed without shared_cores still enforces the stored limit of 2 on the successor.
    let mut finish = landed(ids[3].as_str(), "local_lane", "Landed");
    finish["pressure"] = json!(pressure);
    let (status, reply) = post(&mut conn, "/landed", &finish, at(11.0));
    assert_eq!(status, 200, "{reply}");
    assert!(reply["next"].is_null(), "{reply}");
}

#[test]
fn a_heartbeat_reports_priority_and_an_hour_of_p1_work_is_no_candidate_for_a_peer() {
    let mut conn = open();
    register(&mut conn);
    let ids = file(&mut conn, &[("seasoned", &[], &[]), ("fresh", &[], &[])]);
    conn.execute("UPDATE tickets SET allocation = 200", [])
        .unwrap();
    for (n, (id, session, claimed)) in [
        (&ids[0], "cli-claude-00000001", 0.0),
        (&ids[1], "cli-claude-00000002", 3000.0),
    ]
    .into_iter()
    .enumerate()
    {
        let mut body = claim(id.as_str(), session);
        body["tree"] = json!(format!("tree-0{n}"));
        assert_eq!(post(&mut conn, "/claims", &body, at(claimed)).0, 200);
    }
    let reply = beat(&mut conn, &sampled_beat(), 3600.0);
    assert_eq!(
        reply["build_tickets"]["tickets"][0]["priority"], 1,
        "{reply}"
    );

    let victims = |spare| {
        super::stall_shed_candidates(&conn, "m-1", false, spare, at(3600.0))
            .unwrap()
            .unwrap()
            .victims
    };
    assert_eq!(victims(true), [ids[1].clone()]);
    assert_eq!(victims(false), [ids[1].clone(), ids[0].clone()]);
}
