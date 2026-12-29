//! A daemon's ticket mirror: a copy of the versions of every ticket the hub has served this
//! machine, in a database of its own beside the daemon's (`mirror.db`). The hub's database is
//! the only live copy of the tickets, and its own backups sit on the same disk, so each machine
//! keeps this copy to restore from (`ignite hub restore --from-mirror`).
//!
//! Each version holds the whole ticket, comments and history included, so it is stored as a zstd
//! frame. Versions stored before the mirror compressed them are plain text, and read the same until
//! [`compress_plain`] replaces them.
//!
//! What a stored version says is never changed. [`prune`] deletes versions older than [`KEEP_DAYS`] except
//! the newest of each ticket on each day, and a trigger refuses to delete a ticket's newest
//! version. Each version repeats the whole ticket, so on 2026-12-27 a mirror that deleted nothing
//! held 32,864 versions in 4.9 GB.
//!
//! The daemon decides what to store and when to prune (see the daemon's `mirror` module); this
//! module appends versions, deletes old ones, reads them back as of a moment, and keeps the
//! follower's state.

use std::path::Path;

use rusqlite::types::{Type, ValueRef};
use rusqlite::{Connection, OptionalExtension, params};

use ignite_core::time::Timestamp;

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
    Migration {
        version: 3,
        sql: include_str!("prunable.sql"),
        code: None,
    },
    Migration {
        version: 4,
        sql: include_str!("compressible.sql"),
        code: None,
    },
];

/// The zstd level of a stored version. The daemon compresses a ticket at each of its changes, so
/// speed matters more than the last percent of size.
const LEVEL: i32 = 3;

/// The key in `state` of the last version [`compress_plain`] has compressed.
const COMPRESSED_THROUGH: &str = "compressed_through";

/// How many days every version is kept for. Of the versions received before that, only the newest
/// of each ticket on each UTC day is kept.
pub const KEEP_DAYS: f64 = 14.0;

const DAY_S: f64 = 24.0 * 60.0 * 60.0;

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
    let compressed = frame(ticket, whole_json)?;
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

fn frame(ticket: &str, whole_json: &str) -> Result<Vec<u8>> {
    zstd::encode_all(whole_json.as_bytes(), LEVEL)
        .map_err(|e| StoreError::Invalid(format!("{ticket} was not compressed: {e}")))
}

/// Compresses versions stored as plain text, oldest first, in one transaction that ends once it
/// has read `limit` bytes of them. Returns how many it compressed: zero means that none are left.
///
/// Every plain version is older than every compressed one, so the first compressed version after
/// the last one done here is the end of them.
pub fn compress_plain(conn: &Connection, limit: usize) -> Result<usize> {
    let transaction = conn.unchecked_transaction()?;
    let mut through: i64 = state(&transaction, COMPRESSED_THROUGH)?
        .and_then(|id| id.parse().ok())
        .unwrap_or(0);
    let (mut done, mut read) = (0, 0);
    while read < limit {
        let next = transaction
            .query_row(
                "SELECT id, ticket, CASE typeof(whole_json) WHEN 'text' THEN whole_json END \
                 FROM versions WHERE id > ?1 ORDER BY id LIMIT 1",
                [through],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                    ))
                },
            )
            .optional()?;
        let Some((id, ticket, Some(plain))) = next else {
            break;
        };
        transaction.execute(
            "UPDATE versions SET whole_json = ?2 WHERE id = ?1",
            params![id, frame(&ticket, &plain)?],
        )?;
        through = id;
        read += plain.len().max(1);
        done += 1;
    }
    if done > 0 {
        set_state(&transaction, COMPRESSED_THROUGH, Some(&through.to_string()))?;
    }
    transaction.commit()?;
    Ok(done)
}

/// Deletes up to `limit` versions, oldest first, that were received more than [`KEEP_DAYS`] before
/// `now` and that the same ticket's next version followed on the same UTC day. Returns how many
/// it deleted: fewer than `limit` means that none are left to delete.
pub fn prune(conn: &Connection, now: Timestamp, limit: u32) -> Result<usize> {
    let before = now.plus_seconds(-KEEP_DAYS * DAY_S).to_string();
    // Looking only at the next version, and not for any later one of that day, keeps this fast
    // for a ticket with thousands of versions.
    Ok(conn.execute(
        "DELETE FROM versions WHERE id IN (\
             SELECT old.id FROM versions AS old WHERE old.received_at < ?1 \
             AND substr(old.received_at, 1, 10) = (\
                 SELECT substr(next.received_at, 1, 10) FROM versions AS next \
                 WHERE next.ticket = old.ticket AND next.id > old.id ORDER BY next.id LIMIT 1\
             ) ORDER BY old.received_at LIMIT ?2\
         )",
        params![before, limit],
    )?)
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
    fn versions_are_never_changed_and_a_tickets_newest_is_never_removed() {
        let conn = open_in_memory().unwrap();
        append(&conn, "T.1", "2026-01-01T00:00:00.000Z", 1, "a1").unwrap();
        append(&conn, "T.1", "2026-01-01T01:00:00.000Z", 2, "a2").unwrap();
        append(&conn, "T.2", "2026-01-01T00:00:00.000Z", 1, "b1").unwrap();
        for (sql, refusal) in [
            ("UPDATE versions SET whole_json = 'x'", "append-only"),
            ("DELETE FROM versions", "keeps the newest version"),
            (
                "DELETE FROM versions WHERE ticket = 'T.2'",
                "keeps the newest version",
            ),
        ] {
            let error = conn.execute(sql, []).unwrap_err().to_string();
            assert!(error.contains(refusal), "{sql}: {error}");
        }
        assert_eq!(counts(&conn).unwrap(), (3, 2));
        let older = "DELETE FROM versions WHERE ticket = 'T.1' AND seq = 1";
        assert_eq!(conn.execute(older, []).unwrap(), 1);
    }

    #[test]
    fn pruning_keeps_the_newest_version_the_last_14_days_and_one_version_a_day_before() {
        let conn = open_in_memory().unwrap();
        for (ticket, at, json) in [
            ("T.1", "2026-01-01T08:00:00.000Z", "day 1, first"),
            ("T.1", "2026-01-01T09:00:00.000Z", "day 1, second"),
            ("T.2", "2026-01-01T09:30:00.000Z", "never changed again"),
            ("T.1", "2026-01-01T23:59:59.999Z", "day 1, last"),
            ("T.1", "2026-01-02T00:00:00.000Z", "day 2, first"),
            ("T.1", "2026-01-02T10:00:00.000Z", "day 2, last"),
            ("T.1", "2026-01-06T11:59:59.999Z", "just over 14 days ago"),
            ("T.1", "2026-01-06T12:00:00.000Z", "14 days ago"),
            ("T.1", "2026-01-06T13:00:00.000Z", "less than 14 days ago"),
            ("T.1", "2026-01-20T11:00:00.000Z", "today, first"),
            ("T.1", "2026-01-20T11:30:00.000Z", "today, last"),
        ] {
            append(&conn, ticket, at, 1, json).unwrap();
        }
        let now = Timestamp::parse("2026-01-20T12:00:00.000Z").unwrap();
        let end_of_day_1 = || -> Vec<String> {
            let versions = as_of(&conn, Some("2026-01-01T23:59:59.999Z")).unwrap();
            versions.into_iter().map(|v| v.whole_json).collect()
        };
        let before = end_of_day_1();

        // Two at a time, as the daemon deletes them in batches.
        assert_eq!(prune(&conn, now, 2).unwrap(), 2);
        assert_eq!(prune(&conn, now, 2).unwrap(), 2);
        assert_eq!(prune(&conn, now, 2).unwrap(), 0);

        let mut statement = conn
            .prepare("SELECT id, ticket, received_at, seq, whole_json FROM versions ORDER BY id")
            .unwrap();
        let kept: Vec<String> = statement
            .query_map([], version_row)
            .unwrap()
            .map(|version| version.unwrap().whole_json)
            .collect();
        assert_eq!(
            kept,
            [
                "never changed again",
                "day 1, last",
                "day 2, last",
                "14 days ago",
                "less than 14 days ago",
                "today, first",
                "today, last",
            ]
        );
        assert_eq!(end_of_day_1(), before);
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
    fn plain_versions_are_compressed_in_batches_and_read_the_same() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate::apply(&mut conn, &MIGRATIONS[..1]).unwrap();
        let long = "the same comment again ".repeat(1_000);
        for (seq, json) in [&long, "", "old 3", "old 4"].into_iter().enumerate() {
            conn.execute(
                "INSERT INTO versions (ticket, received_at, seq, whole_json)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    format!("T.{}", seq % 3),
                    format!("2026-01-0{}T00:00:00.000Z", seq + 1),
                    seq as i64,
                    json
                ],
            )
            .unwrap();
        }
        migrate::apply(&mut conn, MIGRATIONS).unwrap();
        append(&conn, "T.0", "2026-01-05T00:00:00.000Z", 9, "new").unwrap();
        let all = || -> Vec<(i64, String, String, i64, String)> {
            let mut statement = conn
                .prepare(
                    "SELECT id, ticket, received_at, seq, whole_json FROM versions ORDER BY id",
                )
                .unwrap();
            statement
                .query_map([], version_row)
                .unwrap()
                .map(|v| v.unwrap())
                .map(|v| (v.id, v.ticket, v.received_at, v.seq, v.whole_json))
                .collect()
        };
        let before = all();

        // The first version alone passes the limit, and the other three stay under it.
        assert_eq!(compress_plain(&conn, 100).unwrap(), 1);
        assert_eq!(all(), before);
        assert_eq!(compress_plain(&conn, 100).unwrap(), 3);
        assert_eq!(compress_plain(&conn, 100).unwrap(), 0);
        assert_eq!(all(), before);
        let (plain, size): (i64, i64) = conn
            .query_row(
                "SELECT sum(typeof(whole_json) = 'text'), sum(length(whole_json)) FROM versions",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(plain, 0);
        assert!(size < 1_000, "{size} bytes for {}", long.len());
        // A compressed version cannot be replaced by another frame.
        let again = "UPDATE versions SET whole_json = CAST('x' AS BLOB)";
        assert!(conn.execute(again, []).is_err());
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
