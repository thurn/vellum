//! A provider reserved for a label takes only tickets that have or inherit that label.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::fleet::{FleetSettings, NO_RESERVATION};
use ignite_core::ids::TicketId;
use ignite_core::protocol::tickets::BatchRequest;
use ignite_store::hub::{self, batch, fleet_settings};

use super::tests::{
    Parent, at, claim, file, file_under, free, open, post, register, release, start,
};

const LABEL: &str = "sprint:proven";

fn reserve(conn: &mut Connection, provider: &str, label: &str) {
    let mut settings = fleet_settings::settings(conn).unwrap();
    let version = settings.version;
    settings.reserve(provider, label);
    fleet_settings::put(conn, version, settings, "operator", start()).unwrap();
}

fn label(conn: &Connection, id: &str, labels: &[&str]) {
    conn.execute(
        "UPDATE tickets SET labels = ?2 WHERE id = ?1",
        rusqlite::params![id, json!(labels).to_string()],
    )
    .unwrap();
}

/// What a worker of `app` on jarvis is offered.
fn offer(conn: &mut Connection, session: &str, app: &str, seconds: f64) -> Value {
    let mut ask = free("m-1", &[session]);
    ask["idle_workers"][0]["app"] = json!(app);
    let (status, reply) = post(conn, "/next", &ask, at(seconds));
    assert_eq!(status, 200, "{reply}");
    reply
}

/// The ticket as `ignite ticket show` receives it.
fn shown(conn: &mut Connection, id: &TicketId) -> Value {
    let request = super::Request {
        method: "GET".into(),
        path: format!("/tickets/{id}"),
        query: Vec::new(),
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let response = crate::routes::tickets::handle(conn, &request, start()).unwrap();
    serde_json::from_slice(&response.body).unwrap()
}

#[test]
fn only_a_ticket_with_or_under_the_label_reaches_the_reserved_provider() {
    let mut conn = open();
    register(&mut conn);
    let request: BatchRequest = serde_json::from_value(json!({"ops": [
        {"op": "create", "fields": {"title": "epic", "type": "epic", "workers": 2}},
        {"op": "create", "fields": {"title": "part", "type": "epic"}, "parent": "$0"},
        {"op": "create", "fields": {"title": "grandchild"}, "parent": "$1"},
    ]}))
    .unwrap();
    let batch::BatchOutcome::Applied(reply) =
        batch::apply(&mut conn, &request, "planner", "m-1", start()).unwrap()
    else {
        panic!("filing conflicted");
    };
    let epic = reply.results[0].id.clone();
    let grandchild = reply.results[2].id.clone();
    let (_, mut loose) = file_under(
        &mut conn,
        Parent::Loose,
        &[("pinned", &[], &[]), ("other", &[], &[])],
    );
    let (other, pinned) = (loose.remove(1), loose.remove(0));
    label(&conn, epic.as_str(), &[LABEL]);
    label(&conn, pinned.as_str(), &["provider:claude"]);
    reserve(&mut conn, "claude", LABEL);

    let first = offer(&mut conn, "local_a", "claude", 0.0);
    assert_eq!(first["ticket"], grandchild.as_str(), "{first}");
    assert_eq!(offer(&mut conn, "local_b", "claude", 1.0), Value::Null);
    let codex = offer(&mut conn, "local_c", "codex", 2.0);
    assert_eq!(codex["ticket"], other.as_str(), "{codex}");
    let ticket = shown(&mut conn, &pinned);
    assert_eq!(
        ticket["unplaceable"], "claude is reserved for sprint:proven",
        "{ticket}"
    );

    reserve(&mut conn, "claude", NO_RESERVATION);
    let freed = offer(&mut conn, "local_d", "claude", 3.0);
    assert_eq!(freed["ticket"], pinned.as_str(), "{freed}");
}

#[test]
fn a_parked_ticket_is_not_continued_by_a_provider_reserved_since() {
    let worker = "cli-claude-1234abcd";
    let mut conn = open();
    register(&mut conn);
    let id = file(&mut conn, &[("parked", &[], &[])]).remove(0);
    let id = id.as_str();
    assert_eq!(
        post(&mut conn, "/claims", &claim(id, worker), at(1.0)).0,
        200
    );
    let mut body = release(id, worker);
    body["cause"] = json!("landing-freeze");
    body["branch"] = json!(format!("refs/ignite/tickets/{id}"));
    assert_eq!(post(&mut conn, "/release", &body, at(10.0)).0, 200);
    reserve(&mut conn, "claude", LABEL);

    assert_eq!(offer(&mut conn, "local_a", "claude", 20.0), Value::Null);
    let fresh = offer(&mut conn, "local_b", "codex", 21.0);
    assert_eq!(fresh["ticket"], id, "{fresh}");
    assert_ne!(fresh["session"], worker);
}

#[test]
fn a_manual_cloud_launch_names_the_reservation() {
    let mut conn = super::cloud_tests::hub_with_cloud();
    let id = file(&mut conn, &[("Part", &["tier:light"], &[])]).remove(0);
    reserve(&mut conn, "claude", LABEL);

    let (status, reply) = super::cloud_tests::manual_launch(&mut conn, "operator", &id, start());
    assert_ne!(status, 200, "{reply}");
    assert!(
        reply
            .to_string()
            .contains("claude is reserved for sprint:proven"),
        "{reply}"
    );
}

#[test]
fn a_write_from_an_older_client_keeps_the_reservation() {
    let mut conn = open();
    reserve(&mut conn, "claude", LABEL);
    let current = hub::fleet_settings::settings(&conn).unwrap();
    let mut sent = json!(current);
    sent.as_object_mut().unwrap().remove("reservations");
    let older: FleetSettings = serde_json::from_value(sent).unwrap();
    fleet_settings::put(&mut conn, current.version, older, "operator", at(1.0)).unwrap();

    let stored = fleet_settings::settings(&conn).unwrap();
    assert_eq!(stored.reservation("claude"), Some(LABEL));
}
