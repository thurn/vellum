use std::cell::Cell;
use std::path::PathBuf;

use rusqlite::TransactionBehavior;

use super::*;
use crate::hub;

fn database(name: &str) -> PathBuf {
    let dir =
        ignite_core::test_files::temp_dir().join(format!("shared-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("hub.db")
}

fn add(conn: &Connection, id: &str) {
    conn.execute(
        "INSERT INTO tickets (id, title, created_at, created_by, updated_at, version)
         VALUES (?1, 't', '2026-12-24T00:00:00Z', 'a', '2026-12-24T00:00:00Z', 1)",
        [id],
    )
    .unwrap();
}

/// How many tickets and edges there are, counting each time they are read.
fn count(conn: &Connection, reads: &Cell<u32>) -> i64 {
    *kept(conn, "count", |conn| {
        reads.set(reads.get() + 1);
        Ok(conn.query_row(
            "SELECT (SELECT COUNT(*) FROM tickets) + (SELECT COUNT(*) FROM edges)",
            [],
            |row| row.get::<_, i64>(0),
        )?)
    })
    .unwrap()
}

#[test]
fn connections_share_a_result_until_a_ticket_or_edge_changes() {
    let path = database("changes");
    let (one, two) = (hub::open(&path).unwrap(), hub::open(&path).unwrap());
    let reads = Cell::new(0);
    add(&one, "TA");
    assert_eq!((count(&one, &reads), count(&two, &reads)), (1, 1));
    assert_eq!(reads.get(), 1);
    // A write to another table keeps it.
    one.execute("INSERT INTO aliases VALUES ('old', 'TA')", [])
        .unwrap();
    assert_eq!((count(&two, &reads), reads.get()), (1, 1));
    // Every kind of change to either table drops it.
    for (sql, expected) in [
        ("INSERT INTO edges (src, dst) VALUES ('TA', 'TB')", 2),
        ("UPDATE edges SET kind = 'related'", 2),
        ("DELETE FROM edges", 1),
        ("UPDATE tickets SET status = 'closed'", 1),
        ("DELETE FROM tickets", 0),
    ] {
        let before = reads.get();
        one.execute(sql, []).unwrap();
        assert_eq!(count(&two, &reads), expected, "{sql}");
        assert_eq!(reads.get(), before + 1, "{sql}");
    }
}

#[test]
fn a_transaction_sees_its_own_writes_and_never_shares_them() {
    let path = database("rollback");
    let (mut one, two) = (hub::open(&path).unwrap(), hub::open(&path).unwrap());
    let reads = Cell::new(0);
    assert_eq!(count(&two, &reads), 0);
    let tx = one
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .unwrap();
    add(&tx, "TA");
    assert_eq!(count(&tx, &reads), 1);
    assert_eq!(count(&two, &reads), 0);
    tx.rollback().unwrap();
    // This write takes the number that the rolled-back one had.
    add(&two, "TB");
    add(&two, "TC");
    two.execute("DELETE FROM tickets", []).unwrap();
    assert_eq!(count(&one, &reads), 0);
}

#[test]
fn an_older_snapshot_reads_its_own_rows() {
    let path = database("snapshot");
    let (mut one, two) = (hub::open(&path).unwrap(), hub::open(&path).unwrap());
    let reads = Cell::new(0);
    let old = one
        .transaction_with_behavior(TransactionBehavior::Deferred)
        .unwrap();
    assert_eq!(count(&old, &reads), 0);
    add(&two, "TA");
    assert_eq!(count(&two, &reads), 1);
    assert_eq!(count(&old, &reads), 0);
    let before = reads.get();
    assert_eq!((count(&two, &reads), reads.get()), (1, before));
}
