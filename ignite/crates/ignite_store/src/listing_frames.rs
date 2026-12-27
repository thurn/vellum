//! The texts of check listings, which the hub's database and each daemon's store alike: once
//! per text, under its SHA-256, as a zstd frame in `listing_frames`.
//!
//! Texts used to be stored uncompressed in `listing_texts`. On December 27, 2026 they took
//! 4.3 GB of the hub's database and 2.4 GB of the daemon's on the same volume, which left too
//! little room for the hub's snapshots. Compressed they take about a fortieth of that.
//! [`compress_texts`] moves the old rows a few at a time.

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::{Result, StoreError};

/// The schema step that adds `listing_frames`, the same in both databases.
pub(crate) const SCHEMA: &str = include_str!("listing_frames.sql");

/// The zstd level of a frame. Listings repeat the same paths, so a low level is enough.
const LEVEL: i32 = 3;

fn encode(text: &str) -> Result<Vec<u8>> {
    zstd::encode_all(text.as_bytes(), LEVEL)
        .map_err(|e| StoreError::Invalid(format!("a listing was not compressed: {e}")))
}

/// The text stored under `digest`, if any.
pub(crate) fn get(conn: &Connection, digest: &str) -> Result<Option<String>> {
    let frame: Option<Vec<u8>> = conn
        .query_row(
            "SELECT frame FROM listing_frames WHERE digest = ?1",
            [digest],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(frame) = frame {
        let unreadable =
            |error: String| StoreError::Invalid(format!("listing text {digest}: {error}"));
        let bytes = zstd::decode_all(frame.as_slice()).map_err(|e| unreadable(e.to_string()))?;
        return String::from_utf8(bytes)
            .map(Some)
            .map_err(|e| unreadable(e.to_string()));
    }
    Ok(conn
        .query_row(
            "SELECT listing FROM listing_texts WHERE digest = ?1",
            [digest],
            |row| row.get(0),
        )
        .optional()?)
}

/// Stores `text` under `digest`, its SHA-256, unless it is stored already. It runs in the
/// transaction that writes the row naming the text, so [`delete_unnamed`] never sees one
/// without the other.
pub(crate) fn put(tx: &Transaction<'_>, digest: &str, text: &str) -> Result<()> {
    let stored: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM listing_digests WHERE digest = ?1)",
        [digest],
        |row| row.get(0),
    )?;
    if !stored {
        tx.execute(
            "INSERT INTO listing_frames (digest, frame) VALUES (?1, ?2)",
            params![digest, encode(text)?],
        )?;
    }
    Ok(())
}

/// Deletes up to `limit` texts of each table that no row of `keys` names in its `digest`
/// column. Returns how many it deleted.
pub(crate) fn delete_unnamed(tx: &Transaction<'_>, keys: &str, limit: i64) -> Result<usize> {
    let mut deleted = 0;
    for table in ["listing_texts", "listing_frames"] {
        deleted += tx.execute(
            &format!(
                "DELETE FROM {table} WHERE digest IN (
                   SELECT t.digest FROM {table} t WHERE NOT EXISTS
                     (SELECT 1 FROM {keys} k WHERE k.digest = t.digest)
                   LIMIT ?1)"
            ),
            [limit],
        )?;
    }
    Ok(deleted)
}

/// Moves up to `limit` texts from `listing_texts` to `listing_frames`, each in a transaction
/// of its own that starts after the text is compressed. Returns how many it moved.
pub fn compress_texts(conn: &Connection, limit: usize) -> Result<usize> {
    for moved in 0..limit {
        let plain: Option<(String, String)> = conn
            .query_row(
                "SELECT digest, listing FROM listing_texts LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((digest, text)) = plain else {
            return Ok(moved);
        };
        let frame = encode(&text)?;
        let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT OR IGNORE INTO listing_frames (digest, frame) VALUES (?1, ?2)",
            params![digest, frame],
        )?;
        tx.execute("DELETE FROM listing_texts WHERE digest = ?1", [&digest])?;
        tx.commit()?;
    }
    Ok(limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::{self, listings};

    #[test]
    fn texts_from_before_compression_are_read_and_then_moved() {
        let conn = hub::open_in_memory().unwrap();
        let text = |n: usize| format!("[{n}]{}", "client/src/lib.rs ".repeat(1_000));
        for n in 0..3 {
            let digest = listings::digest(&text(n));
            conn.execute(
                "INSERT INTO listing_texts (digest, listing) VALUES (?1, ?2)",
                params![digest, text(n)],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO listings (family, hash, listing, machine, at, digest)
                 VALUES (?1, 'h', '', 'm-1', 't', ?2)",
                params![format!("f{n}"), digest],
            )
            .unwrap();
        }
        let count = |table: &str| -> i64 {
            conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
                .unwrap()
        };
        let readable = || {
            for n in 0..3 {
                let family = format!("f{n}");
                assert_eq!(
                    listings::get(&conn, &family, "h").unwrap(),
                    Some(text(n)),
                    "{family}"
                );
                assert_eq!(
                    listings::stored_digest(&conn, &family, "h").unwrap(),
                    Some(listings::digest(&text(n)))
                );
            }
        };
        readable();
        // A listing sent again names the text that is there instead of storing it twice.
        listings::put(&conn, "f0", "h", &text(0), "m-1", "t").unwrap();
        assert_eq!(count("listing_frames"), 0);

        assert_eq!(compress_texts(&conn, 2).unwrap(), 2);
        assert_eq!((count("listing_texts"), count("listing_frames")), (1, 2));
        readable();
        assert_eq!(compress_texts(&conn, 2).unwrap(), 1);
        assert_eq!((count("listing_texts"), count("listing_frames")), (0, 3));
        readable();
        let largest: i64 = conn
            .query_row("SELECT max(length(frame)) FROM listing_frames", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(largest < 1_000, "{largest} bytes for an 18 KB text");
    }
}
