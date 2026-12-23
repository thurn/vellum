//! What the hub tells the landing gate of a train repair, and of its adaptation, to run.

use super::tests::{attribute, lease, register, setup_on, verdicts, write};
use super::*;
use crate::routes::{Request, checks};
use crate::upkeep::tests::{apply, create, start};
use ignite_core::config::Os;
use ignite_core::protocol::hub::TrainGate;
use ignite_core::tipround::shared::train::ADAPTATION_KEY;
use ignite_core::traits::Clock;
use ignite_store::hub::candidate_round::accept_catches;
use ignite_store::hub::open_in_memory;
use ignite_store::hub::train::switch_offs::{self, SwitchOff};
use serde_json::json;

fn asked(conn: &mut Connection, ticket: &str, now: Timestamp) -> Option<TrainGate> {
    let request = Request {
        method: "GET".into(),
        path: "/regressions/train-gate".into(),
        query: vec![("ticket".into(), ticket.into())],
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let reply = checks::handle(conn, &request, now).unwrap();
    assert_eq!(reply.status, 200);
    serde_json::from_slice(&reply.body).unwrap()
}

fn names(checks: &[ignite_core::ids::CheckName]) -> Vec<&str> {
    checks
        .iter()
        .map(ignite_core::ids::CheckName::as_str)
        .collect()
}

#[test]
fn a_repair_proves_its_own_failures_and_an_ordinary_ticket_keeps_the_ordinary_gate() {
    let clock = start();
    let now = clock.now();
    let (mut conn, train, original) = setup_on(open_in_memory().unwrap(), now);
    register(&conn, "m-1", now);
    let failing = ["unit:one", "unit:two", "unit:off"];
    let (held, keys) = verdicts(&mut conn, &train.pin, &failing, false, now);
    let attribution = write(&mut conn, |tx| {
        train::set_phase(tx, &held, Phase::Repairing, now)?;
        lease(tx, &train.pin, &TrainOperation::Attribute(Os::Linux), now)
    });
    let mut owner = String::new();
    for key in &keys {
        owner = attribute(&mut conn, &attribution, key, &original, now);
    }
    write(&mut conn, |tx| {
        switch_offs::record(
            tx,
            &SwitchOff {
                check: keys[2].check.clone(),
                result: keys[2].clone(),
                pin: train.pin.clone(),
                ticket: None,
                reason: "flaky".into(),
                at: now,
            },
        )
    });

    conn.execute(
        "INSERT OR IGNORE INTO candidate_receipts(commit_sha,accepted_at) VALUES(?1,?2)",
        [train.pin.head.as_str(), &now.to_string()],
    )
    .unwrap();
    let displaced = ["unit:displaced".parse().unwrap()];
    accept_catches(&conn, &train.pin.head, &displaced, now).unwrap();

    let gate = asked(&mut conn, &owner, now).expect("the repair has a train gate");
    assert_eq!(names(&gate.failed), ["unit:one", "unit:two"]);
    assert_eq!(names(&gate.witnesses), ["unit:displaced"]);
    assert!(gate.conflicts.is_empty());

    assert_eq!(asked(&mut conn, original.as_str(), now), None);
}

#[test]
fn an_adaptation_proves_the_repairs_failures_and_names_the_conflicted_files() {
    let clock = start();
    let now = clock.now();
    let (mut conn, train, original) = setup_on(open_in_memory().unwrap(), now);
    register(&conn, "m-1", now);
    let (held, keys) = verdicts(&mut conn, &train.pin, &["unit:one"], false, now);
    let attribution = write(&mut conn, |tx| {
        train::set_phase(tx, &held, Phase::Repairing, now)?;
        lease(tx, &train.pin, &TrainOperation::Attribute(Os::Linux), now)
    });
    let owner = attribute(&mut conn, &attribution, &keys[0], &original, now);
    let mut adapt = |conflicts: serde_json::Value| {
        let id = apply(
            &mut conn,
            vec![create("Adapt the repair", TicketType::Bug, None, &[])],
            now,
        )
        .remove(0);
        let data = json!({ADAPTATION_KEY: {
            "ticket": owner, "train": train.pin.train, "conflicts": conflicts,
        }});
        set_columns(&conn, &id, "worker", &[("metadata", data)], now).unwrap();
        asked(&mut conn, &id, now)
    };

    let gate = adapt(json!(["src/a"])).expect("a conflict's adaptation has a train gate");
    assert_eq!(names(&gate.failed), ["unit:one"]);
    assert_eq!(gate.conflicts, ["src/a"]);
    assert!(gate.witnesses.is_empty());

    // Staging kept moving under the replay, so nothing conflicted.
    assert!(adapt(json!([])).unwrap().conflicts.is_empty());
    // The replay's gate failed, or an older hub filed the ticket.
    assert_eq!(adapt(serde_json::Value::Null), None);
}
