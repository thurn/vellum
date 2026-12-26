//! A daemon's ticket mirror: an append-only copy of every version of every ticket the hub has
//! served this machine, in a database of its own beside the daemon's (`mirror.db`). The hub's
//! database is the only live copy of the tickets, and its own backups sit on the same disk, so
//! each machine keeps this copy to restore from (`ignite hub restore --from-mirror`).
//!
//! Each version holds the whole ticket, comments and history included, so it is stored as a zstd
//! frame. Versions stored before the mirror compressed them are plain text, and read the same.
//!
//! The daemon decides what to store (see the daemon's `mirror` module); this module only
//! appends versions, reads them back as of a moment, and keeps the follower's state.

use std::path::Path;

use rusqlite::types::{Type, ValueRef};
use rusqlite::{Connection, OptionalExtension, params};

use crate::migrate::{self, Migration};
use crate::{Result, StoreError};

crate::tables! {
    /// One version of one ticket, as received. `whole_json` is the text, already decompressed.
    Version = "versions" {
        id: i64,
        ticket: String,
        received_at: String,
        seq: i64,
        whole_json: String,
    }

    /// One value of the follower's state.
    State = "state" {
        key: String,
        value: String,
    }
}

/// The mirror's schema, oldest step first. A later change appends a step; it never edits one.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: include_str!("schema.sql"),
        code: None,
    },
    Migration {
        version: 2,
        sql: include_str!("compressed.sql"),
        code: None,
    },
];

/// The zstd level of a stored version. The daemon compresses a ticket at each of its changes, so
/// speed matters more than the last percent of size.
const LEVEL: i32 = 3;

pub fn open(path: &Path) -> Result<Connection> {
    migrate::open(path, MIGRATIONS)
}

pub fn open_in_memory() -> Result<Connection> {
    migrate::open_in_memory(MIGRATIONS)
}

/// The newest stored version of `ticket`.
pub fn latest(conn: &Connection, ticket: &str) -> Result<Option<Version>> {
    Ok(conn
        .query_row(
            "SELECT id, ticket, received_at, seq, whole_json FROM versions \
             WHERE ticket = ?1 ORDER BY id DESC LIMIT 1",
            [ticket],
            version_row,
        )
        .optional()?)
}

/// Appends a version of `ticket`, compressing `whole_json`.
pub fn append(
    conn: &Connection,
    ticket: &str,
    received_at: &str,
    seq: u64,
    whole_json: &str,
) -> Result<()> {
    let compressed = zstd::encode_all(whole_json.as_bytes(), LEVEL)
        .map_err(|e| StoreError::Invalid(format!("{ticket} was not compressed: {e}")))?;
    conn.execute(
        "INSERT INTO versions (ticket, received_at, seq, whole_json) VALUES (?1, ?2, ?3, ?4)",
        params![
            ticket,
            received_at,
            i64::try_from(seq).unwrap_or(i64::MAX),
            compressed
        ],
    )?;
    Ok(())
}

/// The newest version of each ticket received at or before `at`, or the newest of all without
/// `at`, ordered by ticket.
pub fn as_of(conn: &Connection, at: Option<&str>) -> Result<Vec<Version>> {
    let mut statement = conn.prepare(
        "SELECT id, ticket, received_at, seq, whole_json FROM versions WHERE id IN (\
             SELECT MAX(id) FROM versions WHERE ?1 IS NULL OR received_at <= ?1 GROUP BY ticket\
         ) ORDER BY ticket",
    )?;
    let rows = statement.query_map([at], version_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// How many versions the mirror holds, and of how many tickets.
pub fn counts(conn: &Connection) -> Result<(u64, u64)> {
    Ok(conn.query_row(
        "SELECT COUNT(*), COUNT(DISTINCT ticket) FROM versions",
        [],
        |row| {
            Ok((
                u64::try_from(row.get::<_, i64>(0)?).unwrap_or_default(),
                u64::try_from(row.get::<_, i64>(1)?).unwrap_or_default(),
            ))
        },
    )?)
}

/// One value of the follower's state.
pub fn state(conn: &Connection, key: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row("SELECT value FROM state WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()?)
}

/// Sets one value of the follower's state, or removes it for `None`.
pub fn set_state(conn: &Connection, key: &str, value: Option<&str>) -> Result<()> {
    match value {
        Some(value) => conn.execute(
            "INSERT INTO state (key, value) VALUES (?1, ?2) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?,
        None => conn.execute("DELETE FROM state WHERE key = ?1", [key])?,
    };
    Ok(())
}

fn version_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Version> {
    Ok(Version {
        id: row.get(0)?,
        ticket: row.get(1)?,
        received_at: row.get(2)?,
        seq: row.get(3)?,
        whole_json: whole_json(row, 4)?,
    })
}

/// The JSON in `column`: a zstd frame, or plain text in a version stored before the mirror
/// compressed them.
fn whole_json(row: &rusqlite::Row<'_>, column: usize) -> rusqlite::Result<String> {
    match row.get_ref(column)? {
        ValueRef::Blob(frame) => {
            let unreadable = |error: Box<dyn std::error::Error + Send + Sync>| {
                rusqlite::Error::FromSqlConversionFailure(column, Type::Blob, error)
            };
            let bytes = zstd::decode_all(frame).map_err(|e| unreadable(e.into()))?;
            String::from_utf8(bytes).map_err(|e| unreadable(e.into()))
        }
        _ => row.get(column),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_row_structs_match_the_schema() {
        let conn = open_in_memory().unwrap();
        assert_eq!(migrate::version(&conn).unwrap(), MIGRATIONS.len() as u32);
        crate::test_support::assert_rows_match_schema(&conn, TABLES);
        migrate::assert_additive_unless_breaking(MIGRATIONS);
    }

    #[test]
    fn versions_can_be_added_but_never_changed_or_removed() {
        let conn = open_in_memory().unwrap();
        append(&conn, "T.1", "2026-01-01T00:00:00.000Z", 1, "{}").unwrap();
        for sql in [
            "UPDATE versions SET whole_json = 'x'",
            "DELETE FROM versions",
        ] {
            let error = conn.execute(sql, []).unwrap_err().to_string();
            assert!(error.contains("append-only"), "{sql}: {error}");
        }
        assert_eq!(counts(&conn).unwrap(), (1, 1));
    }

    #[test]
    fn versions_from_before_compression_are_read_beside_compressed_ones() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate::apply(&mut conn, &MIGRATIONS[..1]).unwrap();
        let plain = "INSERT INTO versions (ticket, received_at, seq, whole_json)
                     VALUES (?1, '2026-01-01T00:00:00.000Z', 1, ?2)";
        conn.execute(plain, ["T.1", "old 1"]).unwrap();
        conn.execute(plain, ["T.2", "old 2"]).unwrap();
        migrate::apply(&mut conn, MIGRATIONS).unwrap();

        let long = "the same comment again ".repeat(10_000);
        append(&conn, "T.1", "2026-01-02T00:00:00.000Z", 2, &long).unwrap();
        assert_eq!(latest(&conn, "T.1").unwrap().unwrap().whole_json, long);
        assert_eq!(latest(&conn, "T.2").unwrap().unwrap().whole_json, "old 2");
        let read = |at| -> Vec<String> {
            let versions = as_of(&conn, at).unwrap();
            versions.into_iter().map(|v| v.whole_json).collect()
        };
        assert_eq!(read(Some("2026-01-01T12:00:00.000Z")), ["old 1", "old 2"]);
        assert_eq!(read(None), [long.as_str(), "old 2"]);

        let stored: i64 = conn
            .query_row(
                "SELECT max(id), length(whole_json) FROM versions",
                [],
                |row| row.get(1),
            )
            .unwrap();
        assert!(stored < 1_000, "{stored} bytes for {}", long.len());
        // Nothing can add a plain version any more.
        assert!(conn.execute(plain, ["T.3", "new"]).is_err());
    }

    #[test]
    fn as_of_gives_each_tickets_newest_version_by_then() {
        let conn = open_in_memory().unwrap();
        append(&conn, "T.1", "2026-01-01T00:00:00.000Z", 1, "a1").unwrap();
        append(&conn, "T.2", "2026-01-01T00:00:00.000Z", 1, "b1").unwrap();
        append(&conn, "T.1", "2026-01-02T00:00:00.000Z", 2, "a2").unwrap();
        append(&conn, "T.3", "2026-01-03T00:00:00.000Z", 3, "c1").unwrap();
        let json = |versions: Vec<Version>| -> Vec<String> {
            versions.into_iter().map(|v| v.whole_json).collect()
        };
        assert_eq!(
            json(as_of(&conn, Some("2026-01-01T12:00:00.000Z")).unwrap()),
            ["a1", "b1"]
        );
        assert_eq!(json(as_of(&conn, None).unwrap()), ["a2", "b1", "c1"]);
        assert_eq!(latest(&conn, "T.1").unwrap().unwrap().whole_json, "a2");
        assert_eq!(latest(&conn, "T.9").unwrap(), None);
    }
}
