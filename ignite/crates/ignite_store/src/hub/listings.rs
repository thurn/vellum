//! Check family listings that machines share, by family and listing hash. The hub keeps each
//! listing as the text a machine sent and never reads it. Each text is stored once in
//! `listing_texts` under its SHA-256, which the listing rows name.

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use crate::Result;

/// Each machine keeps this many listings of each family so a busy platform cannot evict
/// another platform's listings. With eight, four machines and 248 family names (counting each
/// shard separately) held 3,893 listings of up to 26 MB each on December 21, 2026. Their texts
/// took 6.1 GB. A machine computes and publishes a missing listing again.
pub const KEPT: i64 = 3;

/// The most old listings, and the most unreferenced texts, that one transaction deletes. A text
/// can be 26 MB, so a larger batch would hold the writer lock too long.
const DELETE_BATCH: i64 = 4;

/// The most batches one call of [`prune`] runs, each in its own transaction. Upkeep makes at
/// most one pass a minute. With one batch a pass it deleted under 240 listings an hour while
/// machines stored about 250, so the listings doubled to 8,382 and the database to 37 GB in the
/// two days before December 23, 2026. 25 batches delete up to 6,000 an hour.
const DELETE_BATCHES: usize = 25;

/// The listing stored for `family` under `hash`, if any.
pub fn get(conn: &Connection, family: &str, hash: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT CASE WHEN l.digest IS NULL THEN l.listing ELSE t.listing END
             FROM listings l LEFT JOIN listing_texts t ON t.digest = l.digest
             WHERE l.family = ?1 AND l.hash = ?2",
            params![family, hash],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten())
}

/// Whether the key is stored, without loading the listing.
pub fn contains(conn: &Connection, family: &str, hash: &str) -> Result<bool> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM listings WHERE family = ?1 AND hash = ?2)",
        params![family, hash],
        |row| row.get(0),
    )?)
}

/// The identity of a stored listing text, without loading it. Legacy listings return
/// an empty string so readers can tell that the row exists but must fetch its text.
pub fn stored_digest(conn: &Connection, family: &str, hash: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT coalesce(l.digest, '') FROM listings l
             LEFT JOIN listing_texts t ON t.digest = l.digest
             WHERE l.family = ?1 AND l.hash = ?2 AND (l.digest IS NULL OR t.digest IS NOT NULL)",
            params![family, hash],
            |row| row.get(0),
        )
        .optional()?)
}

/// The identity of listing text on the hub and in its readers.
pub fn digest(text: &str) -> String {
    super::tokens::hash(text)
}

/// Stores a listing `machine` made, replacing one under the same family and hash. The text is
/// written only when no listing has stored the same text before, so storing a listing other
/// machines already sent writes one short row. Older listings are forgotten by [`prune`].
pub fn put(
    conn: &Connection,
    family: &str,
    hash: &str,
    listing: &str,
    machine: &str,
    at: &str,
) -> Result<()> {
    let digest = digest(listing);
    // One transaction, so that `prune` never sees the text before the row that names it.
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    tx.execute(
        "INSERT OR IGNORE INTO listing_texts (digest, listing) VALUES (?1, ?2)",
        params![digest, listing],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO listings (family, hash, listing, machine, at, digest) \
         VALUES (?1, ?2, '', ?3, ?4, ?5)",
        params![family, hash, machine, at, digest],
    )?;
    tx.commit()?;
    Ok(())
}

/// Deletes listings beyond the newest [`KEPT`] of each machine and family, and texts that no
/// listing references, in up to [`DELETE_BATCHES`] batches. Returns the number of listings
/// deleted. Another writer waits for one batch at most, and what is left goes on the next pass.
pub fn prune(conn: &Connection) -> Result<u64> {
    let mut deleted = 0;
    for _ in 0..DELETE_BATCHES {
        let (listings, texts) = prune_batch(conn)?;
        deleted += listings as u64;
        let full = DELETE_BATCH as usize;
        if listings < full && texts < full {
            break;
        }
    }
    Ok(deleted)
}

/// Deletes one batch of old listings and one batch of unreferenced texts in one transaction,
/// and returns how many of each it deleted.
fn prune_batch(conn: &Connection) -> Result<(usize, usize)> {
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let forgotten = tx.execute(
        "DELETE FROM listings WHERE rowid IN (
           SELECT rowid FROM (
             SELECT rowid, row_number() OVER (
               PARTITION BY family, machine ORDER BY at DESC, rowid DESC) AS newest
             FROM listings)
           WHERE newest > ?1 ORDER BY newest DESC LIMIT ?2)",
        params![KEPT, DELETE_BATCH],
    )?;
    let texts = tx.execute(
        "DELETE FROM listing_texts WHERE digest IN (
           SELECT t.digest FROM listing_texts t WHERE NOT EXISTS
             (SELECT 1 FROM listings l WHERE l.digest = t.digest)
           LIMIT ?1)",
        [DELETE_BATCH],
    )?;
    tx.commit()?;
    Ok((forgotten, texts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::open_in_memory;

    #[test]
    fn a_listing_is_shared_by_family_and_hash_and_old_ones_are_forgotten_by_prune() {
        let conn = open_in_memory().unwrap();
        put(
            &conn,
            "unit",
            "h0",
            "[0]",
            "m-1",
            "2026-11-01T00:00:00.000Z",
        )
        .unwrap();
        assert_eq!(get(&conn, "unit", "h0").unwrap().as_deref(), Some("[0]"));
        assert_eq!(get(&conn, "unit", "h1").unwrap(), None);
        for n in 1..=KEPT {
            let at = format!("2026-11-02T00:{:02}:{:02}.000Z", n / 60, n % 60);
            put(&conn, "unit", &format!("h{n}"), "[n]", "m-1", &at).unwrap();
        }
        assert!(
            get(&conn, "unit", "h0").unwrap().is_some(),
            "kept until prune"
        );
        assert_eq!(prune(&conn).unwrap(), 1);
        assert_eq!(
            get(&conn, "unit", "h0").unwrap(),
            None,
            "the oldest is gone"
        );
        assert_eq!(
            get(&conn, "unit", &format!("h{KEPT}")).unwrap().as_deref(),
            Some("[n]")
        );
        assert_eq!(
            texts(&conn),
            1,
            "the text only the oldest named is gone too"
        );
    }

    #[test]
    fn listings_from_one_machine_do_not_evict_another_machines_listing() {
        let conn = open_in_memory().unwrap();
        put(
            &conn,
            "unit",
            "linux-hash",
            "[linux]",
            "m-linux",
            "2026-11-01T00:00:00.000Z",
        )
        .unwrap();
        for n in 1..=KEPT + 2 {
            let at = format!("2026-11-02T00:{:02}:{:02}.000Z", n / 60, n % 60);
            put(&conn, "unit", &format!("mac-{n}"), "[mac]", "m-mac", &at).unwrap();
        }
        assert_eq!(prune(&conn).unwrap(), 2);
        assert_eq!(
            get(&conn, "unit", "linux-hash").unwrap().as_deref(),
            Some("[linux]"),
            "another machine's listing survives pruning"
        );
    }

    #[test]
    fn prune_batches_reach_three_listings_per_family() {
        let conn = open_in_memory().unwrap();
        let at = "2026-11-02T00:00:00.000Z";
        for n in 0..DELETE_BATCH + 4 {
            put(
                &conn,
                "unit",
                &format!("h{n}"),
                &format!("[{n}]"),
                "m-1",
                at,
            )
            .unwrap();
        }
        put(&conn, "other", "h0", "[0]", "m-1", at).unwrap();

        assert_eq!(prune_batch(&conn).unwrap().0, DELETE_BATCH as usize);
        assert_eq!(texts(&conn), 5);
        assert_eq!(prune_batch(&conn).unwrap().0, 1);
        assert_eq!(prune_batch(&conn).unwrap().0, 0);
        assert_eq!(texts(&conn), 4);
        assert_eq!(get(&conn, "other", "h0").unwrap().as_deref(), Some("[0]"));
        for n in 0..DELETE_BATCH + 4 {
            assert_eq!(
                contains(&conn, "unit", &format!("h{n}")).unwrap(),
                n > DELETE_BATCH
            );
        }
    }

    #[test]
    fn prune_batches_texts_orphaned_by_replacing_a_listing() {
        let conn = open_in_memory().unwrap();
        for n in 0..DELETE_BATCH + 2 {
            put(&conn, "unit", "h", &format!("[{n}]"), "m-1", "t").unwrap();
        }
        assert_eq!(prune_batch(&conn).unwrap().0, 0);
        assert_eq!(texts(&conn), 2);
        assert_eq!(prune_batch(&conn).unwrap().0, 0);
        assert_eq!(texts(&conn), 1);
        assert!(get(&conn, "unit", "h").unwrap().is_some());
    }

    #[test]
    fn one_prune_deletes_more_listings_than_arrive_between_passes() {
        let conn = open_in_memory().unwrap();
        // About ten times the busiest hour measured, divided into passes a minute apart.
        let arrivals = 50;
        for n in 0..KEPT + arrivals {
            let at = format!("2026-11-02T00:{:02}:{:02}.000Z", n / 60, n % 60);
            let text = format!("[{n}]");
            put(&conn, "unit", &format!("h{n}"), &text, "m-1", &at).unwrap();
        }
        assert_eq!(prune(&conn).unwrap(), arrivals as u64);
        assert_eq!(texts(&conn), KEPT);
        for n in arrivals..KEPT + arrivals {
            assert!(contains(&conn, "unit", &format!("h{n}")).unwrap());
        }
    }

    #[test]
    fn the_same_text_under_many_hashes_is_stored_once() {
        let conn = open_in_memory().unwrap();
        let at = "2026-11-01T00:00:00.000Z";
        put(&conn, "unit", "h1", "[same]", "m-1", at).unwrap();
        put(&conn, "unit", "h2", "[same]", "m-2", at).unwrap();
        put(&conn, "other", "h1", "[same]", "m-2", at).unwrap();
        assert_eq!(texts(&conn), 1);
        assert_eq!(
            get(&conn, "other", "h1").unwrap().as_deref(),
            Some("[same]")
        );
    }

    #[test]
    fn a_listing_stored_before_texts_were_shared_is_still_found() {
        let conn = open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO listings (family, hash, listing, machine, at) \
             VALUES ('unit', 'h0', '[old]', 'm-1', '2026-11-01T00:00:00.000Z')",
            [],
        )
        .unwrap();
        assert_eq!(get(&conn, "unit", "h0").unwrap().as_deref(), Some("[old]"));
        assert!(contains(&conn, "unit", "h0").unwrap());
    }

    fn texts(conn: &Connection) -> i64 {
        conn.query_row("SELECT count(*) FROM listing_texts", [], |row| row.get(0))
            .unwrap()
    }
}
