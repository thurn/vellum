use rusqlite::params;

use ignite_store::hub;

use super::super::super::refusals::REFUSALS_SQL;
use super::super::{LANDED_SQL, RECORDS_SQL};
use super::NOW;

#[test]
fn the_refusals_query_uses_the_index_of_refusals() {
    let conn = hub::open_in_memory().unwrap();
    let plan: String = conn
        .query_row(
            &format!("EXPLAIN QUERY PLAN {REFUSALS_SQL}"),
            params![NOW, "-24 hours"],
            |row| row.get(3),
        )
        .unwrap();
    assert!(plan.contains("records_land_refusals"), "{plan}");
}

/// The ledger reads each landing's cloud records through the ticket index, never the whole
/// `records` table.
#[test]
fn the_records_query_uses_the_ticket_index() {
    let conn = hub::open_in_memory().unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {RECORDS_SQL}"))
        .unwrap();
    let details: Vec<String> = statement
        .query_map(
            params![
                "T1",
                "cse_1",
                "2026-11-17T18:00:00Z",
                "2026-11-17T20:00:00Z",
                None::<String>,
            ],
            |row| row.get::<_, String>(3),
        )
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(
        details.iter().any(|d| d.contains("records_ticket")),
        "{details:?}"
    );
    assert!(
        !details.iter().any(|d| d.starts_with("SCAN")),
        "{details:?}"
    );
}

#[test]
fn the_landing_query_looks_up_history_by_ticket() {
    let conn = hub::open_in_memory().unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {LANDED_SQL}"))
        .unwrap();
    let details: Vec<String> = statement
        .query_map(params![NOW, "-24 hours"], |row| row.get(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(
        details
            .iter()
            .any(|d| d.contains("SEARCH h USING PRIMARY KEY (ticket=?")),
        "{details:?}"
    );
    assert!(
        details
            .iter()
            .filter(|d| d.starts_with("SCAN "))
            .all(|d| d == "SCAN t"),
        "{details:?}"
    );
}
