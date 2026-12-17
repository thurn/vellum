//! A release with `needs` that conflicts with the ticket's `machine:` pin (see
//! `dispatch_releases.rs`): the pin goes, or the release is refused, so that the released
//! ticket is never one that no machine could take.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::protocol::tickets::Status;
use ignite_store::hub::tickets;

use super::super::cloud_tests::{change_log, hub_with_cloud};
use super::super::placeable::Placement;
use super::super::tests::{at, claim, file, post, release};

/// Files a ticket with `labels` in the hub of `hub_with_cloud`, where `jarvis` and `multivac`
/// offer `fleet` and the cloud offers no capability, and claims it on `jarvis`.
fn claimed(labels: &[&str]) -> (Connection, String) {
    let mut conn = hub_with_cloud();
    let id = file(&mut conn, &[("measure", labels, &[])])
        .remove(0)
        .to_string();
    let (status, reply) = post(&mut conn, "/claims", &claim(&id, "local_a"), at(0.0));
    assert_eq!(status, 200, "{reply}");
    (conn, id)
}

fn release_needing(conn: &mut Connection, id: &str, needs: &str) -> (u16, Value) {
    let mut body = release(id, "local_a");
    body["needs"] = json!(needs);
    post(conn, "/release", &body, at(1.0))
}

fn labels(conn: &Connection, id: &str) -> Vec<String> {
    tickets::load(conn, id).unwrap().unwrap().labels
}

fn refusal(conn: &Connection, id: &str) -> Option<String> {
    let id = id.parse().unwrap();
    Placement::load(conn, at(2.0))
        .unwrap()
        .refusal(conn, &id, at(2.0))
        .unwrap()
}

#[test]
fn a_cloud_pinned_ticket_released_needing_the_fleet_loses_its_pin() {
    let (mut conn, id) = claimed(&["machine:cloud"]);
    let (status, reply) = release_needing(&mut conn, &id, "needs:fleet");
    assert_eq!(status, 200, "{reply}");
    let note = reply["note"].as_str().unwrap();
    assert!(note.contains("removed machine:cloud"), "{note}");
    let labels = labels(&conn, &id);
    assert!(labels.contains(&"needs:fleet".to_owned()), "{labels:?}");
    assert!(
        !labels.iter().any(|label| label.starts_with("machine:")),
        "{labels:?}"
    );
    assert_eq!(refusal(&conn, &id), None, "a fleet machine can take it");
    assert!(
        change_log(&conn).contains(&format!("local_a: {note}")),
        "{:?}",
        change_log(&conn)
    );
}

#[test]
fn a_ticket_pinned_to_one_machine_released_needing_another_is_pinned_to_that_one_only() {
    let (mut conn, id) = claimed(&["machine:cygnus"]);
    let (status, reply) = release_needing(&mut conn, &id, "jarvis");
    assert_eq!(status, 200, "{reply}");
    let pins: Vec<String> = labels(&conn, &id)
        .into_iter()
        .filter(|label| label.starts_with("machine:"))
        .collect();
    assert_eq!(pins, ["machine:jarvis"]);
    assert_eq!(refusal(&conn, &id), None);
}

#[test]
fn a_release_that_no_machine_could_take_even_unpinned_is_refused_and_changes_nothing() {
    let (mut conn, id) = claimed(&["machine:cloud"]);
    // No declared machine runs Windows.
    let (status, reply) = release_needing(&mut conn, &id, "windows");
    assert_eq!(status, 409, "{reply}");
    let error = reply["error"].as_str().unwrap();
    assert!(error.contains("no machine could ever take"), "{error}");
    let ticket = tickets::load(&conn, &id).unwrap().unwrap();
    assert_eq!(ticket.status, Status::InProgress);
    assert_eq!(ticket.labels, ["machine:cloud"]);
    assert_eq!(ticket.needs_os, None);
}
