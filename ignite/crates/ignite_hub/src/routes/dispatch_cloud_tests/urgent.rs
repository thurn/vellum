//! An urgent ticket (allocation 1000) is placed in the next dispatch round even when the cloud
//! is at its session cap and every fleet machine holds its build-ticket limit, while tickets at
//! a lower allocation keep waiting.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::dispatch_pressure::DispatchPressure;
use ignite_core::ids::TicketId;

use super::super::tests::claim;
use super::{ask, at, free, hub_with_cloud, post, refusal, set_cloud, ticket};

/// An explained ask from `machine` (`m-1` or `m-2`), which has 2.2 shared cores and so a
/// build-ticket limit of 1. Its claimed ticket `holder` occupies one of six build slots.
fn ask_at_limit(conn: &mut Connection, machine: &str, holder: &TicketId, seconds: f64) -> Value {
    let session = format!("local_{machine}_{seconds}");
    let mut body = free(machine, &[session.as_str()]);
    body["pressure"] = json!(DispatchPressure {
        build_slots: 6,
        build_slots_free: 5,
        slot_holders: [holder.clone()].into_iter().collect(),
        ..DispatchPressure::default()
    });
    body["admit_cores"] = json!(2.2);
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
fn an_urgent_ticket_goes_one_past_a_full_fleet_while_the_cloud_is_at_its_cap() {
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
        let waiting = ask_at_limit(&mut conn, machine, holder, 4.0);
        assert!(
            refusal(&waiting).contains("1 build tickets held, limit 1"),
            "{waiting}"
        );
    }

    // Two urgent fixes arrive. Each machine takes one past its limit, and only one.
    let mut urgent: Vec<TicketId> = ["urgent one", "urgent two"]
        .into_iter()
        .map(|title| ticket(&mut conn, title, &[], "engine/src/urgent.rs"))
        .collect();
    // They tie on allocation and age, so the lower of their random ids goes first.
    urgent.sort_unstable_by(|a, b| a.as_str().cmp(b.as_str()));
    for id in &urgent {
        set_allocation(&conn, id, 1000);
    }
    let first = ask_at_limit(&mut conn, "m-1", &held[0], 5.0);
    assert_eq!(first["ticket"], urgent[0].as_str(), "{first}");
    let full = ask_at_limit(&mut conn, "m-1", &held[0], 6.0);
    assert!(
        refusal(&full).contains("2 build tickets held, limit 1 and 1 more for allocation 1000"),
        "{full}"
    );
    let second = ask_at_limit(&mut conn, "m-2", &held[1], 7.0);
    assert_eq!(second["ticket"], urgent[1].as_str(), "{second}");

    // The ordinary ticket and the P0 ticket at allocation 300 still wait.
    for (machine, holder) in [("m-1", &held[0]), ("m-2", &held[1])] {
        let waiting = ask_at_limit(&mut conn, machine, holder, 8.0);
        assert!(waiting["ticket"].is_null(), "{waiting}");
        assert!(refusal(&waiting).contains("wait for cores"), "{waiting}");
    }
}
