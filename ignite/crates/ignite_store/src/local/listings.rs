//! The machine's copy of check family listings, by family and listing hash, used before the
//! hub is asked.

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

use ignite_core::time::Timestamp;

use crate::{Result, listing_frames};

/// How many listings of one family are kept on this machine.
pub const KEPT: i64 = 4;

/// Listings older than this many days are forgotten by [`prune`].
pub const KEEP_DAYS: f64 = 7.0;

/// A single text can take tens of megabytes. Limit the work under the writer lock
/// and let the next maintenance pass collect any remaining orphans.
const DELETE_BATCH: i64 = 4;

/// After a downgrade, an older daemon can insert a key or rename it to its previous
/// version. Invalidate any newer-format copy so it cannot reappear on upgrade.
/// Both writers allocate rowids above both tables to break timestamp ties.
pub(super) fn support_older_writers(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "CREATE TRIGGER legacy_listing_insert AFTER INSERT ON listings BEGIN
           UPDATE listings SET rowid = (SELECT max(rowid) + 1 FROM listing_keys)
           WHERE rowid = NEW.rowid AND NEW.rowid <= (SELECT max(rowid) FROM listing_keys);
           DELETE FROM listing_keys WHERE family = NEW.family AND hash = NEW.hash;
         END;
         CREATE TRIGGER legacy_listing_move AFTER UPDATE OF hash ON listings BEGIN
           DELETE FROM listing_keys WHERE family = NEW.family AND hash = NEW.hash;
         END;",
    )?;
    Ok(())
}

/// The listing stored for `family` under `hash`, if any.
pub fn get(conn: &Connection, family: &str, hash: &str) -> Result<Option<String>> {
    let row: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT NULL, listing FROM listings WHERE family = ?1 AND hash = ?2
             UNION ALL
             SELECT digest, NULL FROM listing_keys WHERE family = ?1 AND hash = ?2",
            params![family, hash],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    text_of(conn, row)
}

/// The text of an entry: a digest that names it, or the listing an older daemon stored.
fn text_of(
    conn: &Connection,
    entry: Option<(Option<String>, Option<String>)>,
) -> Result<Option<String>> {
    match entry {
        Some((Some(digest), _)) => listing_frames::get(conn, &digest),
        Some((None, listing)) => Ok(listing),
        None => Ok(None),
    }
}

/// The newest listing stored for `family` under any hash, if any.
/// This can include a listing from before the family declared its listing inputs.
/// Reuse requires comparing the package hashes or reading the exact key with [`get`].
pub fn latest(conn: &Connection, family: &str) -> Result<Option<String>> {
    // Pick the key before looking up its text. A missing text is a miss even if
    // an older version is still readable.
    let row: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT digest, CASE WHEN digest IS NULL
                            THEN (SELECT listing FROM listings WHERE rowid = seq) END
             FROM (SELECT seq, digest FROM listing_entries WHERE family = ?1
                   ORDER BY at DESC, seq DESC LIMIT 1)",
            [family],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    text_of(conn, row)
}

/// When the newest listing stored for `family` was made or copied here, if one is stored.
pub fn newest_at(conn: &Connection, family: &str) -> Result<Option<Timestamp>> {
    let at: Option<String> = conn.query_row(
        "SELECT max(at) FROM listing_entries WHERE family = ?1",
        [family],
        |row| row.get(0),
    )?;
    Ok(at.and_then(|at| at.parse().ok()))
}

/// Two trees can share a listing hash but differ in the files named by individual checks.
/// Keep the displaced version under a local name that no hexadecimal hash can equal.
/// It retains its age and counts towards the same per-family limit as any other listing.
pub fn replace(conn: &Connection, family: &str, hash: &str, listing: &str, at: &str) -> Result<()> {
    let digest = crate::hub::tokens::hash(listing);
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let previous = format!("previous:{hash}");
    // Convert a displaced legacy listing only when it changes. Leaving it in
    // listings under the previous hash would let a downgraded daemon return it
    // as the latest listing. Keep its timestamp and position among ties.
    let legacy: Option<String> = tx
        .query_row(
            "SELECT listing FROM listings WHERE family = ?1 AND hash = ?2",
            params![family, hash],
            |row| row.get(0),
        )
        .optional()?;
    let moved = if let Some(old) = legacy.filter(|text| text != listing) {
        let old_digest = crate::hub::tokens::hash(&old);
        listing_frames::put(&tx, &old_digest, &old)?;
        tx.execute(
            "INSERT OR REPLACE INTO listing_keys (rowid, family, hash, digest, at)
                 SELECT rowid, family, ?3, ?4, at FROM listings WHERE family = ?1 AND hash = ?2",
            params![family, hash, previous, old_digest],
        )?
    } else {
        // A missing text cannot displace a readable predecessor.
        tx.execute(
            "UPDATE OR REPLACE listing_keys SET hash = ?3
             WHERE family = ?1 AND hash = ?2 AND digest <> ?4
               AND EXISTS (SELECT 1 FROM listing_digests t WHERE t.digest = listing_keys.digest)",
            params![family, hash, previous, digest],
        )?
    };
    if moved != 0 {
        tx.execute(
            "DELETE FROM listings WHERE family = ?1 AND hash = ?2",
            params![family, previous],
        )?;
    }
    store(&tx, family, hash, &digest, listing, at)?;
    tx.commit()?;
    Ok(())
}

/// The last distinct listing displaced by [`replace`] for these exact inputs.
pub fn previous(conn: &Connection, family: &str, hash: &str) -> Result<Option<String>> {
    get(conn, family, &format!("previous:{hash}"))
}

/// Stores a listing, replacing one under the same family and hash, and forgets all but the
/// [`KEPT`] newest listings of the family.
pub fn put(conn: &Connection, family: &str, hash: &str, listing: &str, at: &str) -> Result<()> {
    let digest = crate::hub::tokens::hash(listing);
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    store(&tx, family, hash, &digest, listing, at)?;
    tx.commit()?;
    Ok(())
}

fn store(
    tx: &Transaction<'_>,
    family: &str,
    hash: &str,
    digest: &str,
    listing: &str,
    at: &str,
) -> Result<()> {
    listing_frames::put(tx, digest, listing)?;
    tx.execute(
        "DELETE FROM listings WHERE family = ?1 AND hash = ?2",
        params![family, hash],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO listing_keys (rowid, family, hash, digest, at)
         SELECT max(coalesce((SELECT max(rowid) FROM listings), 0),
                    coalesce((SELECT max(rowid) FROM listing_keys), 0)) + 1, ?1, ?2, ?3, ?4",
        params![family, hash, digest, at],
    )?;
    forget(
        tx,
        "SELECT legacy, seq FROM listing_age WHERE family = ?1 AND newest > ?2",
        params![family, KEPT],
    )?;
    Ok(())
}

/// Take one snapshot of the ranks across both tables before deleting any keys.
fn forget(tx: &Transaction<'_>, sql: &str, params: impl rusqlite::Params) -> Result<u64> {
    let forgotten = tx
        .prepare(sql)?
        .query_map(params, |row| {
            Ok((row.get::<_, bool>(0)?, row.get::<_, i64>(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut legacy = tx.prepare("DELETE FROM listings WHERE rowid = ?1")?;
    let mut shared = tx.prepare("DELETE FROM listing_keys WHERE rowid = ?1")?;
    for &(old, seq) in &forgotten {
        if old {
            legacy.execute([seq])?;
        } else {
            shared.execute([seq])?;
        }
    }
    Ok(forgotten.len() as u64)
}

/// Forgets all but the [`KEPT`] newest listings of each family, and any listing older than
/// [`KEEP_DAYS`] days. Returns how many keys were deleted, excluding their shared texts.
pub fn prune(conn: &Connection, now: Timestamp) -> Result<u64> {
    let cutoff = now.plus_seconds(-KEEP_DAYS * 86_400.0).to_string();
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Immediate)?;
    let forgotten = forget(
        &tx,
        "SELECT legacy, seq FROM listing_age WHERE at < ?1 OR newest > ?2",
        params![cutoff, KEPT],
    )?;
    listing_frames::delete_unnamed(&tx, "listing_keys", DELETE_BATCH)?;
    tx.commit()?;
    Ok(forgotten)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::{MIGRATIONS, open_in_memory};
    use crate::migrate;

    fn texts(conn: &Connection) -> i64 {
        conn.query_row("SELECT count(*) FROM listing_digests", [], |row| row.get(0))
            .unwrap()
    }

    fn legacy_put(conn: &Connection, hash: &str, text: &str, at: &str) {
        conn.execute(
            "INSERT OR REPLACE INTO listings (family, hash, listing, at) VALUES ('unit', ?1, ?2, ?3)",
            params![hash, text, at],
        ).unwrap();
    }

    #[test]
    fn two_keys_share_one_large_listing_even_after_one_is_replaced() {
        let conn = open_in_memory().unwrap();
        let at = Timestamp::EPOCH.to_string();
        let large = "x".repeat(1024 * 1024);
        put(&conn, "unit", "a", &large, &at).unwrap();
        put(&conn, "unit", "b", &large, &at).unwrap();
        assert_eq!(texts(&conn), 1);
        assert_eq!(get(&conn, "unit", "a").unwrap().unwrap(), large);
        for text in ["second", "third", "third"] {
            replace(&conn, "unit", "a", text, &at).unwrap();
        }
        assert_eq!(prune(&conn, Timestamp::EPOCH).unwrap(), 0);
        assert_eq!(texts(&conn), 3);
        assert_eq!(get(&conn, "unit", "b").unwrap().unwrap(), large);
        assert_eq!(
            previous(&conn, "unit", "a").unwrap().as_deref(),
            Some("second")
        );
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("third"));
    }

    #[test]
    fn an_upgrade_preserves_legacy_keys_until_superseded_even_across_a_downgrade() {
        let old = &MIGRATIONS[..35];
        let mut conn = migrate::open_in_memory(old).unwrap();
        let at = Timestamp::EPOCH.to_string();
        legacy_put(&conn, "other", "untouched", &at);
        legacy_put(&conn, "h", "first", &at);
        migrate::apply(&mut conn, MIGRATIONS).unwrap();
        assert_eq!(texts(&conn), 0);
        assert_eq!(get(&conn, "unit", "h").unwrap().as_deref(), Some("first"));
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("first"));
        replace(&conn, "unit", "h", "second", &at).unwrap();
        assert_eq!(
            previous(&conn, "unit", "h").unwrap().as_deref(),
            Some("first")
        );
        migrate::apply(&mut conn, old).unwrap();
        let latest_legacy: String = conn.query_row(
            "SELECT listing FROM listings WHERE family = 'unit' ORDER BY at DESC, rowid DESC LIMIT 1",
            [], |r| r.get(0)
        ).unwrap();
        assert_eq!(latest_legacy, "untouched");
        legacy_put(&conn, "h", "third", &at);
        migrate::apply(&mut conn, MIGRATIONS).unwrap();
        assert_eq!(get(&conn, "unit", "h").unwrap().as_deref(), Some("third"));
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("third"));
        replace(&conn, "unit", "h", "fourth", &at).unwrap();
        assert_eq!(
            previous(&conn, "unit", "h").unwrap().as_deref(),
            Some("third")
        );
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("fourth"));
    }

    #[test]
    fn the_newest_time_covers_every_key_of_one_family() {
        let conn = open_in_memory().unwrap();
        assert_eq!(newest_at(&conn, "unit").unwrap(), None);
        let at = |s: f64| Timestamp::EPOCH.plus_seconds(s);
        legacy_put(&conn, "a", "old", &at(20.0).to_string());
        put(&conn, "unit", "b", "new", &at(10.0).to_string()).unwrap();
        put(&conn, "other", "c", "other", &at(30.0).to_string()).unwrap();
        assert_eq!(newest_at(&conn, "unit").unwrap(), Some(at(20.0)));
        replace(&conn, "unit", "b", "newer", &at(25.0).to_string()).unwrap();
        assert_eq!(newest_at(&conn, "unit").unwrap(), Some(at(25.0)));
    }

    #[test]
    fn tied_times_have_one_order_for_latest_put_and_prune() {
        let conn = open_in_memory().unwrap();
        let at = Timestamp::EPOCH.to_string();
        for n in 0..KEPT {
            legacy_put(&conn, &n.to_string(), "old", &at);
        }
        put(&conn, "unit", "a", "a", &at).unwrap();
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("a"));
        assert_eq!(get(&conn, "unit", "0").unwrap(), None);
        legacy_put(&conn, "b", "b", &at);
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("b"));
        assert_eq!(prune(&conn, Timestamp::EPOCH).unwrap(), 1);
        assert_eq!(get(&conn, "unit", "1").unwrap(), None);
        for n in 0..KEPT - 1 {
            legacy_put(&conn, &format!("extra{n}"), "extra", &at);
        }
        assert_eq!(prune(&conn, Timestamp::EPOCH).unwrap(), (KEPT - 1) as u64);
        assert_eq!(get(&conn, "unit", "a").unwrap(), None);
        assert_eq!(get(&conn, "unit", "b").unwrap().as_deref(), Some("b"));
    }

    #[test]
    fn failed_writes_restore_legacy_and_displaced_keys_and_leave_no_text() {
        let conn = open_in_memory().unwrap();
        let at = Timestamp::EPOCH.to_string();
        legacy_put(&conn, "a", "legacy", &at);
        replace(&conn, "unit", "b", "first", &at).unwrap();
        replace(&conn, "unit", "b", "second", &at).unwrap();
        conn.execute_batch(
            "CREATE TRIGGER fail BEFORE INSERT ON listing_keys BEGIN
               SELECT raise(ABORT, 'failed key write');
             END;",
        )
        .unwrap();
        assert!(put(&conn, "unit", "a", "lost", &at).is_err());
        assert!(replace(&conn, "unit", "b", "lost", &at).is_err());
        assert_eq!(get(&conn, "unit", "a").unwrap().as_deref(), Some("legacy"));
        assert_eq!(get(&conn, "unit", "b").unwrap().as_deref(), Some("second"));
        assert_eq!(
            previous(&conn, "unit", "b").unwrap().as_deref(),
            Some("first")
        );
        assert_eq!(texts(&conn), 2);
    }

    #[test]
    fn missing_text_is_a_miss_and_cannot_displace_a_previous_version() {
        let conn = open_in_memory().unwrap();
        let at = Timestamp::EPOCH.to_string();
        replace(&conn, "unit", "h", "first", &at).unwrap();
        replace(&conn, "unit", "h", "lost", &at).unwrap();
        let lost = crate::hub::tokens::hash("lost");
        let deleted = conn.execute("DELETE FROM listing_frames WHERE digest = ?1", [lost]);
        assert_eq!(deleted.unwrap(), 1);
        assert_eq!(get(&conn, "unit", "h").unwrap(), None);
        assert_eq!(latest(&conn, "unit").unwrap(), None);
        replace(&conn, "unit", "h", "third", &at).unwrap();
        assert_eq!(
            previous(&conn, "unit", "h").unwrap().as_deref(),
            Some("first")
        );
    }

    #[test]
    fn expiry_keeps_shared_text_and_prune_collects_orphans_in_batches() {
        let conn = open_in_memory().unwrap();
        let now = Timestamp::EPOCH.plus_seconds((KEEP_DAYS + 1.0) * 86_400.0);
        let old = Timestamp::EPOCH.to_string();
        legacy_put(&conn, "old", "legacy", &old);
        put(&conn, "other", "old", "shared", &old).unwrap();
        put(&conn, "unit", "new", "shared", &now.to_string()).unwrap();
        for n in 0..=DELETE_BATCH {
            put(&conn, "retired", "old", &n.to_string(), &old).unwrap();
        }
        assert_eq!(texts(&conn), DELETE_BATCH + 2);
        assert_eq!(prune(&conn, now).unwrap(), 3);
        assert_eq!(texts(&conn), 2);
        assert_eq!(prune(&conn, now).unwrap(), 0);
        assert_eq!(texts(&conn), 1);
        assert_eq!(
            get(&conn, "unit", "new").unwrap().as_deref(),
            Some("shared")
        );
    }

    #[test]
    fn a_listing_is_found_by_family_and_hash_and_old_ones_are_forgotten() {
        let conn = open_in_memory().unwrap();
        put(&conn, "unit", "h0", "[0]", "2026-11-01T00:00:00.000Z").unwrap();
        assert_eq!(get(&conn, "unit", "h0").unwrap().as_deref(), Some("[0]"));
        assert_eq!(get(&conn, "unit", "h1").unwrap(), None);
        assert_eq!(get(&conn, "other", "h0").unwrap(), None);
        put(&conn, "other", "h0", "[x]", "2026-11-01T00:00:00.000Z").unwrap();
        for n in 1..=KEPT {
            let at = format!("2026-11-02T00:00:{n:02}.000Z");
            put(&conn, "unit", &format!("h{n}"), "[n]", &at).unwrap();
        }
        assert_eq!(
            get(&conn, "unit", "h0").unwrap(),
            None,
            "the oldest is gone"
        );
        assert!(get(&conn, "unit", &format!("h{KEPT}")).unwrap().is_some());
        assert!(get(&conn, "other", "h0").unwrap().is_some(), "per family");
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("[n]"));
        assert_eq!(latest(&conn, "other").unwrap().as_deref(), Some("[x]"));
        assert_eq!(latest(&conn, "none").unwrap(), None);
    }

    #[test]
    fn replacing_a_listing_keeps_one_distinct_predecessor_with_its_original_age() {
        let conn = open_in_memory().unwrap();
        let old = Timestamp::EPOCH;
        let now = old.plus_seconds((KEEP_DAYS + 1.0) * 86_400.0);
        for text in ["a", "b", "c", "c"] {
            replace(&conn, "unit", "h", text, &old.to_string()).unwrap();
        }
        assert_eq!(latest(&conn, "unit").unwrap().as_deref(), Some("c"));
        assert_eq!(previous(&conn, "unit", "h").unwrap().as_deref(), Some("b"));
        assert_eq!(previous(&conn, "unit", "other").unwrap(), None);
        replace(&conn, "unit", "h", "d", &now.to_string()).unwrap();
        assert_eq!(previous(&conn, "unit", "h").unwrap().as_deref(), Some("c"));
        assert_eq!(prune(&conn, now).unwrap(), 1);
        assert_eq!(previous(&conn, "unit", "h").unwrap(), None);
        assert_eq!(get(&conn, "unit", "h").unwrap().as_deref(), Some("d"));
    }

    #[test]
    fn prune_enforces_per_family_cap_and_age_limit() {
        let conn = open_in_memory().unwrap();
        let start: Timestamp = "2026-11-01T00:00:00.000Z".parse().unwrap();
        // Insert more than KEPT rows directly, as a database from before KEPT was lowered has.
        for n in 0..8 {
            let at = start.plus_seconds(f64::from(n) * 60.0).to_string();
            conn.execute(
                "INSERT INTO listings (family, hash, listing, at) VALUES ('unit', ?1, '[u]', ?2)",
                params![format!("h{n}"), at],
            )
            .unwrap();
        }
        // Retired family older than KEEP_DAYS.
        let old = start.plus_seconds(-8.0 * 86_400.0).to_string();
        put(&conn, "retired", "r0", "[r]", &old).unwrap();

        let deleted = prune(&conn, start.plus_seconds(3600.0)).unwrap();
        assert_eq!(deleted, 5, "4 excess from unit + 1 expired from retired");
        assert_eq!(get(&conn, "unit", "h0").unwrap(), None);
        assert_eq!(get(&conn, "unit", "h3").unwrap(), None);
        assert!(get(&conn, "unit", "h4").unwrap().is_some());
        assert!(get(&conn, "unit", "h7").unwrap().is_some());
        assert_eq!(get(&conn, "retired", "r0").unwrap(), None);
    }
}
