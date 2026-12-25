//! How long the hub keeps each train's evidence.
//!
//! A platform's evidence for one generation names every key the generation required, passed,
//! failed or deferred, 70 to 170 MB of JSON on a real fleet.
//! On 2026-12-18 the hub kept every row of trains 1 to 9, 3.5 GiB of its database, and each new
//! train added about 400 MB more, which filled the volume that holds the hub.
//!
//! The readers of the full evidence need only these rows:
//!
//! - verification, repairs, deferrals and switch-offs read the open train's generations, and
//!   `earlier_obligations` and `earlier_failures` read its earlier generations;
//! - `verdict_ages` reads the last generation of the newest promoted train (the shipped `master`)
//!   and the previous promoted train so a newly promoted train that changes a deferred check's
//!   inputs still knows when that check last had a verdict at `master` (a verdict at an older
//!   train is carried by the previous measurement);
//! - upkeep's finished-train alert reads the open train's current generation.
//!
//! The history of older trains (the Trains page and `ignite train show`) reads the small
//! summaries in `train_evidence_counts` and `train_family_verdicts`, which are kept.
//!
//! So [`prune`] keeps every generation of the newest [`KEEP_TRAINS`] trains and of any train
//! that is not complete, plus the newest [`KEEP_SHIPPED`] promoted generations, and deletes the
//! rest.
//!
//! The keys a generation deferred are in `train_deferred`, over 99% of what a verifier reports.
//! Only a train's current generation and the promoted ones need theirs, so [`prune`] deletes a
//! platform's older ones even while the train is open.

use rusqlite::{Connection, OptionalExtension, params};

use crate::Result;

/// How many of the newest trains keep every generation's evidence: the open train and the one
/// before it, so a rollback or a reader that looks one train back still finds it.
pub const KEEP_TRAINS: i64 = 2;

/// How many of the newest promoted generations keep their evidence: the shipped `master` and
/// the one before it, so `verdict_ages` still sees a deferred check's verdict at the previous
/// `master` even after a new train cuts.
pub const KEEP_SHIPPED: i64 = 2;

/// Deletes one row of `train_evidence` or `train_deferred` outside the retention above and
/// returns how many it deleted (zero or one). A row can be over 100 MB, and freeing its pages
/// holds the write lock while SQLite walks them, so each upkeep pass deletes one. Upkeep then
/// returns the freed pages to the filesystem with `compaction::release_free_pages`.
pub fn prune(conn: &Connection) -> Result<u64> {
    for (table, superseded) in [
        (
            "train_deferred",
            "OR EXISTS (SELECT 1 FROM train_deferred n
                        WHERE n.train = e.train AND n.platform = e.platform
                          AND n.generation > e.generation)",
        ),
        ("train_evidence", ""),
    ] {
        let doomed: Option<(i64, i64, String)> = conn
            .query_row(
                &format!(
                    "WITH kept(train) AS (
                       SELECT id FROM (SELECT id FROM train_records ORDER BY id DESC LIMIT ?1)
                       UNION
                       SELECT id FROM train_records
                       WHERE coalesce(json_extract(record_json, '$.phase'), '') <> 'complete'),
                     shipped(train, generation) AS (
                       SELECT p.train, p.generation FROM train_phases p
                       JOIN train_records r ON r.id = p.train
                       WHERE p.phase = 'promoting' AND r.rollback_json IS NULL
                       ORDER BY p.at DESC LIMIT ?2)
                     SELECT e.train, e.generation, e.platform FROM {table} e
                     WHERE (e.train NOT IN (SELECT train FROM kept) {superseded})
                       AND NOT EXISTS (SELECT 1 FROM shipped s
                                       WHERE s.train = e.train AND s.generation = e.generation)
                     ORDER BY e.train, e.generation, e.platform LIMIT 1"
                ),
                params![KEEP_TRAINS, KEEP_SHIPPED],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        if let Some((train, generation, platform)) = doomed {
            let deleted = conn.execute(
                &format!(
                    "DELETE FROM {table} WHERE train = ?1 AND generation = ?2 AND platform = ?3"
                ),
                params![train, generation, platform],
            )?;
            return Ok(deleted as u64);
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub;

    fn rows(conn: &Connection) -> Vec<(i64, i64, String)> {
        let mut select = conn
            .prepare(
                "SELECT train, generation, platform FROM train_evidence
                 ORDER BY train, generation, platform",
            )
            .unwrap();
        select
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    #[test]
    fn keeps_the_newest_trains_the_open_train_and_the_shipped_generations() {
        let conn = hub::open_in_memory().unwrap();
        // Trains 0 to 4: trains 0, 1 and 2 shipped, train 3 promoted but was rolled back, and
        // train 4 is open. Trains 1 and 2 are the newest two shipped generations, so train 0
        // is pruned.
        for (id, phase, rollback) in [
            (0, "complete", None),
            (1, "complete", None),
            (2, "complete", None),
            (3, "complete", Some("{}")),
            (4, "verifying", None),
        ] {
            conn.execute(
                "INSERT INTO train_records(id, record_json, rollback_json) VALUES (?1, ?2, ?3)",
                params![id, format!(r#"{{"phase":"{phase}"}}"#), rollback],
            )
            .unwrap();
        }
        for (train, generation, at) in [
            (0, 1, "2026-11-30T00:00:00Z"),
            (1, 1, "2026-12-01T00:00:00Z"),
            (2, 2, "2026-12-02T00:00:00Z"),
            (3, 1, "2026-12-03T00:00:00Z"),
        ] {
            conn.execute(
                "INSERT INTO train_phases(train, generation, phase, at)
                 VALUES (?1, ?2, 'promoting', ?3)",
                params![train, generation, at],
            )
            .unwrap();
        }
        for train in 0..=4 {
            for generation in 1..=2 {
                for platform in ["linux", "macos"] {
                    conn.execute(
                        "INSERT INTO train_evidence(train, generation, platform, evidence_json)
                         VALUES (?1, ?2, ?3, '{}')",
                        params![train, generation, platform],
                    )
                    .unwrap();
                }
            }
        }
        let mut deleted = 0;
        loop {
            let once = prune(&conn).unwrap();
            assert!(once <= 1, "one row a pass");
            if once == 0 {
                break;
            }
            deleted += once;
        }
        assert_eq!(deleted, 8);
        let kept: Vec<_> = rows(&conn)
            .into_iter()
            .map(|(train, generation, platform)| format!("{train}.{generation}.{platform}"))
            .collect();
        assert_eq!(
            kept,
            [
                "1.1.linux",
                "1.1.macos",
                "2.2.linux",
                "2.2.macos",
                "3.1.linux",
                "3.1.macos",
                "3.2.linux",
                "3.2.macos",
                "4.1.linux",
                "4.1.macos",
                "4.2.linux",
                "4.2.macos",
            ]
        );
    }

    #[test]
    fn an_open_train_older_than_the_newest_keeps_its_evidence() {
        let conn = hub::open_in_memory().unwrap();
        for (id, phase) in [(1, "repairing"), (2, "complete"), (3, "complete")] {
            conn.execute(
                "INSERT INTO train_records(id, record_json) VALUES (?1, ?2)",
                params![id, format!(r#"{{"phase":"{phase}"}}"#)],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO train_evidence(train, generation, platform, evidence_json)
             VALUES (1, 1, 'linux', '{}')",
            [],
        )
        .unwrap();
        assert_eq!(prune(&conn).unwrap(), 0);
        assert_eq!(rows(&conn).len(), 1);
    }

    #[test]
    fn an_open_train_keeps_the_deferred_keys_of_its_newest_generation_only() {
        let conn = hub::open_in_memory().unwrap();
        conn.execute(
            "INSERT INTO train_records(id, record_json) VALUES (1, '{\"phase\":\"verifying\"}')",
            [],
        )
        .unwrap();
        for (generation, platform) in [(1, "linux"), (2, "linux"), (1, "macos")] {
            conn.execute(
                "INSERT INTO train_deferred(train, generation, platform, keys_json)
                 VALUES (1, ?1, ?2, '[]')",
                params![generation, platform],
            )
            .unwrap();
        }
        assert_eq!(prune(&conn).unwrap(), 1);
        assert_eq!(prune(&conn).unwrap(), 0);
        let left: String = conn
            .query_row(
                "SELECT group_concat(generation || platform, ' ' ORDER BY platform)
                 FROM train_deferred",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(left, "2linux 1macos");
    }
}
