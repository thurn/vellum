//! What cloud sessions cost, priced from the tokens they report.

use std::path::Path;

use rusqlite::{Connection, params};
use serde_json::{Value, json};

use ignite_store::hub;

use super::{lines, now, part, spend, ticket};
use crate::routes::Request;
use crate::routes::ledger::handle;

/// One request of `session` for `ticket`, of the given input, output, cache-write and
/// cache-read tokens.
fn usage(conn: &Connection, session: &str, ticket: &str, model: &str, tokens: [u32; 4]) {
    conn.execute(
        "INSERT INTO cloud_usage VALUES (?1, \
            (SELECT 'r' || count(*) FROM cloud_usage), ?2, ?3, '2026-11-17T09:00:00.000Z', \
            ?4, ?5, ?6, ?7, '2026-11-17T09:00:00.000Z')",
        params![
            session, ticket, model, tokens[0], tokens[1], tokens[2], tokens[3]
        ],
    )
    .unwrap();
}

/// The ledger with a price file in which `claude-a` costs $1, $10, $2 and $0.5 per million
/// input, output, cache-write and cache-read tokens, and twice that over 3 million of context.
fn priced_ledger(conn: &mut Connection) -> Value {
    // One file for each test's thread, since tests run side by side.
    let name = format!("ledger-prices-{:?}.json", std::thread::current().id());
    let file = ignite_core::test_files::temp_dir().join(name);
    let old = json!({"input": 100, "output": 100, "cache_write": 100, "cache_read": 100});
    let new = json!({"input": 1, "output": 10, "cache_write": 2, "cache_write_1h": 4,
        "cache_read": 0.5, "above": {"tokens": 3_000_000, "input": 2, "output": 20,
        "cache_write": 4, "cache_read": 1}});
    let prices = json!({"tables": [
        {"as_of": "2026-11-01", "models": {"claude-a": new}},
        {"as_of": "2026-10-01", "models": {"claude-a": old}},
    ]});
    std::fs::write(&file, prices.to_string()).unwrap();
    ledger(conn, Some(&file))
}

fn ledger(conn: &mut Connection, prices: Option<&Path>) -> Value {
    let request = Request {
        method: "GET".to_owned(),
        path: "/ledger".to_owned(),
        query: Vec::new(),
        writer: None,
        body: Vec::new(),
        headers: Vec::new(),
    };
    let response = handle(conn, &request, prices, now()).unwrap();
    serde_json::from_slice(&response.body).unwrap()
}

fn costly(reply: &Value) -> Vec<(String, f64)> {
    part(reply, "costly")["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            let ticket = row["ticket"].as_str().unwrap().to_owned();
            (ticket, row["dollars"].as_f64().unwrap())
        })
        .collect()
}

#[test]
fn a_ticket_worked_only_in_the_cloud_is_priced_and_listed_as_costly() {
    let mut conn = hub::open_in_memory().unwrap();
    ticket(&conn, "TCLOUD", "task", "open", &[]);
    ticket(&conn, "TFLEET", "task", "open", &[]);
    spend(&conn, "TFLEET", "2026-11-17T09:00:00Z", 1.0, 3.0);
    let million = 1_000_000;
    // $1 + $10 + $2 + $0.5, at the 5-minute cache-write price.
    usage(&conn, "cse_one", "TCLOUD", "claude-a", [million; 4]);
    // A model id with a suffix, over the long-context threshold: twice $4 of input.
    usage(
        &conn,
        "cse_one",
        "TCLOUD",
        "claude-a-20261101",
        [4 * million, 0, 0, 0],
    );

    let reply = priced_ledger(&mut conn);

    assert_eq!(
        costly(&reply),
        [("TCLOUD".to_owned(), 21.5), ("TFLEET".to_owned(), 3.0)]
    );
    assert!(lines(&reply, "mix")[1].starts_with("sustaining      1.0 h  $      24"));
    assert_eq!(lines(&reply, "mix").len(), 5);
}

#[test]
fn a_session_with_a_posted_window_is_counted_once() {
    let mut conn = hub::open_in_memory().unwrap();
    ticket(&conn, "TBOTH", "task", "open", &[]);
    // `spend` names a window's transcript after the ticket, as a cloud session's transcript
    // is named after the session.
    spend(&conn, "TBOTH", "2026-11-17T09:00:00Z", 1.0, 3.0);
    usage(&conn, "TBOTH", "TBOTH", "claude-a", [1_000_000, 0, 0, 0]);
    // The window is priced from the uploaded transcript, which holds no subagent's request.
    conn.execute(
        "INSERT INTO cloud_usage VALUES ('TBOTH', 'subagent:req_1', 'TBOTH', 'claude-a', \
            '2026-11-17T09:00:00.000Z', 1000000, 0, 0, 0, '2026-11-17T09:00:00.000Z')",
        [],
    )
    .unwrap();

    assert_eq!(
        costly(&priced_ledger(&mut conn)),
        [("TBOTH".to_owned(), 4.0)]
    );
}

#[test]
fn a_model_with_no_price_is_named() {
    let mut conn = hub::open_in_memory().unwrap();
    ticket(&conn, "TCLOUD", "task", "open", &[]);
    usage(&conn, "cse_one", "TCLOUD", "claude-new", [10, 10, 0, 0]);
    usage(&conn, "cse_one", "TCLOUD", "<synthetic>", [0; 4]);

    let reply = priced_ledger(&mut conn);
    assert_eq!(
        lines(&reply, "mix")[5..],
        ["no price for model claude-new: 1 cloud requests are left out of the dollars"]
    );
    assert!(costly(&reply).is_empty());

    let unconfigured = ledger(&mut conn, None);
    assert!(lines(&unconfigured, "mix")[5].starts_with("cloud sessions cannot be priced"));
}
