//! Temporary allocations: when upkeep restores the earlier value, and what cancels that.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::ids::TicketId;
use ignite_store::hub::tickets;

use super::super::tests::{at, claim, open, post, register, release, start};
use super::epic_queue::{queued_hub, update, weights};
use super::write;
use crate::upkeep::temporary_weights::restore;

fn hub() -> (Connection, TicketId, TicketId) {
    let mut conn = open();
    register(&mut conn);
    let ids = write(
        &mut conn,
        &json!([
            {"op":"create","fields":{"type":"epic","title":"Set","allocation":900}},
            {"op":"create","fields":{"title":"Landing fix"}}
        ]),
    );
    (conn, ids[0].clone(), ids[1].clone())
}

fn allocation(conn: &Connection, id: &TicketId) -> Option<u32> {
    let ticket = tickets::load(conn, id.as_str()).unwrap().unwrap();
    assert_eq!(ticket.allocation, ticket.workers);
    ticket.allocation
}

fn temporary(weight: u32, until: &impl ToString) -> Value {
    json!({"allocation": weight, "allocation_until": until.to_string()})
}

#[test]
fn a_temporary_weight_ends_at_its_time() {
    let (mut conn, epic, _) = hub();
    update(&mut conn, &epic, &temporary(1, &at(600.0))).unwrap();
    // A second one replaces it, and still ends at the value before the first.
    update(&mut conn, &epic, &temporary(2, &at(900.0))).unwrap();
    assert!(restore(&mut conn, at(899.0)).unwrap().is_empty());
    assert_eq!(allocation(&conn, &epic), Some(2));
    assert_eq!(restore(&mut conn, at(900.0)).unwrap(), [epic.to_string()]);
    assert_eq!(allocation(&conn, &epic), Some(900));
    assert!(restore(&mut conn, at(960.0)).unwrap().is_empty());
    let past = update(&mut conn, &epic, &temporary(1, &start())).unwrap_err();
    assert!(past.contains("has passed"), "{past}");
}

#[test]
fn a_temporary_weight_ends_when_its_ticket_is_claimed_even_if_it_was_given_back() {
    let (mut conn, epic, fix) = hub();
    update(&mut conn, &epic, &temporary(1, &fix)).unwrap();
    assert!(restore(&mut conn, at(60.0)).unwrap().is_empty());
    let claimed = post(&mut conn, "/claims", &claim(fix.as_str(), "w"), at(61.0));
    assert_eq!(claimed.0, 200);
    let refused = update(&mut conn, &epic, &temporary(3, &fix)).unwrap_err();
    assert!(refused.contains("already claimed"), "{refused}");
    let released = post(&mut conn, "/release", &release(fix.as_str(), "w"), at(62.0));
    assert_eq!(released.0, 200);
    assert_eq!(restore(&mut conn, at(120.0)).unwrap(), [epic.to_string()]);
    assert_eq!(allocation(&conn, &epic), Some(900));
    // Closing the ticket ends one too.
    let later = json!({"ops": [{"op":"update","id":epic,"set":temporary(1, &fix)}]});
    let later = serde_json::from_value(later).unwrap();
    ignite_store::hub::batch::apply(&mut conn, &later, "test", "", at(130.0)).unwrap();
    assert!(restore(&mut conn, at(140.0)).unwrap().is_empty());
    update(&mut conn, &fix, &json!({"status": "closed"})).unwrap();
    assert_eq!(restore(&mut conn, at(180.0)).unwrap().len(), 1);
}

#[test]
fn a_later_edit_of_the_allocation_cancels_the_restoration() {
    let (mut conn, epic, _) = hub();
    update(&mut conn, &epic, &temporary(1, &at(600.0))).unwrap();
    update(&mut conn, &epic, &json!({"title": "Set, renamed"})).unwrap();
    update(&mut conn, &epic, &json!({"allocation": 1})).unwrap();
    assert!(restore(&mut conn, at(700.0)).unwrap().is_empty());
    assert_eq!(allocation(&conn, &epic), Some(1));
}

#[test]
fn a_temporary_weight_replaces_the_one_of_a_queue_until_it_ends() {
    let (mut conn, epics) = queued_hub();
    update(&mut conn, &epics[1], &temporary(1, &at(600.0))).unwrap();
    // The epic keeps its place, so the epics after it keep their weights.
    let now = weights(&conn, &epics);
    assert_eq!((now[1], now[3]), (Some(1), Some(4500)));
    let shown = |conn: &Connection| {
        let ticket = tickets::load(conn, epics[1].as_str()).unwrap().unwrap();
        let weights = ignite_store::hub::epic_queues::Weights::load(conn).unwrap();
        ignite_store::hub::epic_queues::in_force(&weights, &ticket)
            .unwrap()
            .to_string()
    };
    assert_eq!(
        shown(&conn),
        format!(
            "1 (temporary until {}, then its place in the queue sets)",
            at(600.0)
        )
    );
    restore(&mut conn, at(600.0)).unwrap();
    assert_eq!(weights(&conn, &epics)[1], Some(6000));
    assert_eq!(shown(&conn), "6000 (place 2 in the queue sets)");
}

#[test]
fn the_epics_page_and_the_ticket_say_where_a_weight_comes_from() {
    let (mut conn, epics) = queued_hub();
    update(&mut conn, &epics[3], &temporary(7, &at(600.0))).unwrap();
    let page = crate::dashboard::pool::epics(&conn, "/", "1", start())
        .unwrap()
        .body;
    for shown in [
        "Allocation 6000",
        "place 2 in the queue sets",
        "Allocation 7<",
        "temporary until",
    ] {
        assert!(page.contains(shown), "{shown} in {page}");
    }
    let detail = |conn: &mut Connection, id: &TicketId| {
        let request = crate::routes::Request {
            method: "GET".into(),
            path: format!("/tickets/{id}"),
            query: Vec::new(),
            writer: None,
            body: Vec::new(),
            headers: Vec::new(),
        };
        let response = crate::routes::tickets::handle(conn, &request, start()).unwrap();
        serde_json::from_slice::<Value>(&response.body).unwrap()["weight"].clone()
    };
    assert_eq!(
        detail(&mut conn, &epics[1]),
        json!({"weight": 6000, "source": {"from": "queue", "queue": "sets", "place": 2}})
    );
    // A parked epic is in the queue but takes no place.
    assert_eq!(detail(&mut conn, &epics[2])["weight"], 0);
    assert_eq!(detail(&mut conn, &epics[3])["source"]["from"], "temporary");
}
