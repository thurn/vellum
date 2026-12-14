use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::{BatchRequest, Operation, TicketFields, TicketType};
use ignite_store::hub;
use rusqlite::Connection;
use serde_json::json;

use super::{ask_with_cores, at, claim, open, post, register, start};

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
