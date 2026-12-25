//! An urgent build gets the next free slot when the cloud is full.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::ids::TicketId;

use super::super::tests::claim;
use super::{ask, at, free, hub_with_cloud, post, refusal, set_cloud, ticket};

/// One of six build slots is held. The shared cores determine the build-ticket limit.
fn ask_with_limit(
    conn: &mut Connection,
    machine: &str,
    holder: &TicketId,
    seconds: f64,
    limit: u32,
) -> Value {
    let session = format!("local_{machine}_{seconds}");
    let mut body = free(machine, &[session.as_str()]);
    body["pressure"] = json!(DispatchPressure {
        build_slots: 6,
        build_slots_free: 5,
        // Only urgent builds may skip queue recovery. The build limit still applies.
        recovery_seconds: 45,
        slot_holders: [holder.clone()].into_iter().collect(),
        ..DispatchPressure::default()
    });
    body["admit_cores"] = json!(2.2 * f64::from(limit));
    body["explain"] = json!(true);
    let (status, reply) = post(conn, "/next", &body, at(seconds));
    assert_eq!(status, 200, "{reply}");
    reply
}

fn set_allocation(conn: &Connection, id: &TicketId, allocation: u32) {
    conn.execute(
        "UPDATE tickets SET allocation = ?2 WHERE id = ?1",
        rusqlite::params![id.as_str(), allocation],
    )
    .unwrap();
}

#[test]
fn an_urgent_ticket_waits_for_build_capacity_while_the_cloud_is_at_its_cap() {
    let mut conn = hub_with_cloud();
    set_cloud(&mut conn, true, 1);
    let filler = ticket(&mut conn, "cloud filler", &[], "engine/src/filler.rs");
    assert_eq!(
        ask(&mut conn, "m-1", true, at(1.0))["ticket"],
        filler.as_str()
    );

    // Each fleet machine holds one build ticket, its limit.
    let held: Vec<TicketId> = ["held on jarvis", "held on multivac"]
        .into_iter()
        .map(|title| ticket(&mut conn, title, &[], "engine/src/held.rs"))
        .collect();
    for (n, (id, machine)) in held.iter().zip(["m-1", "m-2"]).enumerate() {
        let mut body = claim(id.as_str(), &format!("remote_{n}"));
        body["machine"] = json!(machine);
        assert_eq!(post(&mut conn, "/claims", &body, at(2.0)).0, 200);
    }
    ticket(&mut conn, "ordinary", &[], "engine/src/ordinary.rs");
    let p0 = ticket(&mut conn, "plain P0", &[], "engine/src/p0.rs");
    set_allocation(&conn, &p0, 300);

    assert_eq!(
        refusal(&ask(&mut conn, "m-1", true, at(3.0))),
        "claude is at its cloud cap: 1 of 1 sessions open"
    );
    for (machine, holder) in [("m-1", &held[0]), ("m-2", &held[1])] {
        let waiting = ask_with_limit(&mut conn, machine, holder, 4.0, 1);
        assert!(
            refusal(&waiting).contains("1 build tickets held, limit 1"),
            "{waiting}"
        );
    }

    // Two urgent fixes arrive. Neither can start until the machines report more cores.
    let mut urgent: Vec<TicketId> = ["urgent one", "urgent two"]
        .into_iter()
        .map(|title| ticket(&mut conn, title, &[], "engine/src/urgent.rs"))
        .collect();
    // They tie on allocation and age, so the lower of their random ids goes first.
    urgent.sort_unstable_by(|a, b| a.as_str().cmp(b.as_str()));
    for id in &urgent {
        set_allocation(&conn, id, 1000);
    }
    let waiting = ask_with_limit(&mut conn, "m-1", &held[0], 4.5, 1);
    assert!(
        refusal(&waiting).contains("1 build tickets held, limit 1"),
        "{waiting}"
    );
    let first = ask_with_limit(&mut conn, "m-1", &held[0], 5.0, 2);
    assert_eq!(first["ticket"], urgent[0].as_str(), "{first}");
    let full = ask_with_limit(&mut conn, "m-1", &held[0], 6.0, 2);
    assert!(
        refusal(&full).contains("2 build tickets held, limit 2"),
        "{full}"
    );
    let second = ask_with_limit(&mut conn, "m-2", &held[1], 7.0, 2);
    assert_eq!(second["ticket"], urgent[1].as_str(), "{second}");

    // The ordinary ticket and the P0 ticket at allocation 300 still wait.
    for (machine, holder) in [("m-1", &held[0]), ("m-2", &held[1])] {
        let waiting = ask_with_limit(&mut conn, machine, holder, 8.0, 2);
        assert!(waiting["ticket"].is_null(), "{waiting}");
        assert!(
            refusal(&waiting).contains("2 build tickets held, limit 2"),
            "{waiting}"
        );
    }
}
