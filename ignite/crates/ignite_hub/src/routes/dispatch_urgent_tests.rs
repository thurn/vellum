//! Urgent tickets outside the weighted epics, which go ahead of the epics' shares while they
//! hold under a quarter of the working sessions.

use rusqlite::Connection;
use serde_json::{Value, json};

use ignite_core::ids::TicketId;

use super::super::tests::{at, claim, claim_reserved, open, post, register};
use super::{ask, write};

/// Two epics of weight 8000 with ready work, whose tickets hold `working` sessions, and
/// `urgent` standalone tickets of allocation 1000. Returns the urgent tickets, oldest first.
fn busy_hub(working: usize, urgent: usize) -> (Connection, Vec<TicketId>) {
    let mut conn = open();
    register(&mut conn);
    let mut ops = vec![
        json!({"op":"create","fields":{"type":"epic","title":"First set","allocation":8000}}),
        json!({"op":"create","fields":{"type":"epic","title":"Second set","allocation":8000}}),
    ];
    for n in 0..working + 8 {
        let parent = format!("${}", n % 2);
        ops.push(json!({"op":"create","parent":parent,"fields":{"title":"Card batch"}}));
    }
    // An urgent child of an epic is only first within its epic.
    ops.push(json!({"op":"create","parent":"$1","fields":{"title":"Child","allocation":1000}}));
    for _ in 0..urgent {
        ops.push(json!({"op":"create","fields":{"title":"Landing fix","allocation":1000}}));
    }
    let ids = write(&mut conn, &json!(ops));
    conn.execute(
        "UPDATE tickets SET cores = 0.1, body = ?1 WHERE type = 'task'",
        ["Edit `docs/guide.md`"],
    )
    .unwrap();
    for (n, id) in ids[2..2 + working].iter().enumerate() {
        let body = claim(id.as_str(), &format!("remote_{n}"));
        assert_eq!(post(&mut conn, "/claims", &body, at(0.0)).0, 200);
    }
    let fixes = ids[ids.len() - urgent..].to_vec();
    for (n, id) in fixes.iter().enumerate() {
        let created = at(-100.0 + f64::from(u32::try_from(n).unwrap()));
        conn.execute(
            "UPDATE tickets SET created_at = ?2 WHERE id = ?1",
            [id.as_str(), &created.to_string()],
        )
        .unwrap();
    }
    (conn, fixes)
}

fn take(conn: &mut Connection, n: u32) -> String {
    let (session, reserved) = ask(conn, n);
    let body = claim_reserved(&reserved, &session);
    assert_eq!(post(conn, "/claims", &body, at(f64::from(n))).0, 200);
    reserved["ticket"].as_str().unwrap().to_owned()
}

#[test]
fn an_urgent_general_ticket_gets_the_next_free_slot_from_epics_that_weigh_8000() {
    let (mut conn, fixes) = busy_hub(3, 1);
    assert_eq!(take(&mut conn, 1), fixes[0].as_str());
}

#[test]
fn urgent_tickets_past_a_quarter_of_the_sessions_wait_for_their_pools_turn() {
    let (mut conn, fixes) = busy_hub(6, 4);
    // None of 6 sessions, then 1 of 7, holds an urgent ticket. At 2 of 8 that is a quarter, so
    // the epics go first, and at 2 of 9 the third fix starts.
    assert_eq!(take(&mut conn, 1), fixes[0].as_str());
    assert_eq!(take(&mut conn, 2), fixes[1].as_str());
    let third = take(&mut conn, 3);
    assert!(!fixes.iter().any(|fix| fix.as_str() == third), "{third}");
    assert_eq!(take(&mut conn, 4), fixes[2].as_str());
    let fifth = take(&mut conn, 5);
    assert!(!fixes.iter().any(|fix| fix.as_str() == fifth), "{fifth}");
}

#[test]
fn a_parked_urgent_ticket_stays_parked() {
    let (mut conn, fixes) = busy_hub(3, 2);
    conn.execute(
        "UPDATE tickets SET labels = '[\"needs:person\"]' WHERE id = ?1",
        [fixes[0].as_str()],
    )
    .unwrap();
    assert_eq!(take(&mut conn, 1), fixes[1].as_str());
    let mut settings = ignite_store::hub::fleet_settings::settings(&conn).unwrap();
    let version = settings.version;
    settings.allocations = Some(ignite_core::fleet::Allocations {
        general: Some(0),
        ..ignite_core::fleet::Allocations::default()
    });
    ignite_store::hub::fleet_settings::put(&mut conn, version, settings, "test", at(1.0)).unwrap();
    let (mut parked, fixes) = (conn, fixes);
    let (_, next): (_, Value) = ask(&mut parked, 9);
    assert_ne!(next["ticket"], fixes[0].as_str());
}
