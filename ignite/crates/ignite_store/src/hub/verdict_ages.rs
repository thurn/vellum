//! Each check family's oldest `master` verdict, measured by upkeep once an hour and kept in the
//! metadata table. `GET /fleet`, `ignite train show` and the dashboard's Trains page show it.
//!
//! A train requires only its forced and best-valued checks and defers the rest, which the
//! verifiers and helpers run at the shipped `master` afterwards. No check should go more than a
//! day without a verdict at some `master`. The figure is measured over the checks the newest
//! promoted train listed at its head, the shipped `master`: the keys its last generation's
//! evidence required or deferred, on every platform. A check with a stored result at its exact
//! key there has a verdict at that `master`, from the later of the result's storing and the
//! promotion. One without has its newest result at any input hash. For each family the figure
//! names the check whose verdict is oldest, so a reader can see that the bound holds.
//!
//! On December 17 the figure was read from every check that was on, at any input hash. It
//! showed 17 families over the bound, up to 72 hours. In eight of them every check over a day
//! was a name `master` no longer lists (a test that was renamed or moved to another crate),
//! whose old results stay in the cache until nobody has looked them up for three days. Others
//! were nightly families that no train lists, and checks whose inputs had not changed, so
//! `master` reused a result stored days earlier. Without a promoted train, the figure falls
//! back to every check that is on.
//!
//! Finding it reads every key of the shipped generation, over 300,000 on macOS, so it is
//! measured hourly as `startups` is and never on a request. A check whose results the cache has
//! all pruned, because nobody looked any of them up for three days (`results::KEEP_DAYS`), is
//! not counted: the cache cannot say when it last ran.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use ignite_core::ids::CheckName;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{FamilyVerdictAge, VerdictAges};

use super::meta;
use super::results::parse;
use crate::Result;

/// The metadata key that holds the last [`VerdictAges`].
const KEY: &str = "family_verdict_ages";

/// How long a measurement is shown before upkeep measures again.
pub const EVERY_SECONDS: f64 = 3_600.0;

/// The last measurement, if upkeep has made one.
pub fn stored(conn: &Connection) -> Result<Option<VerdictAges>> {
    meta::get(conn, KEY)
}

/// Measures every family's oldest verdict and stores the measurement, unless it was measured
/// less than [`EVERY_SECONDS`] before `now`. Returns whether it measured. The measurement is a
/// read outside any transaction, and only the store at the end writes.
pub fn refresh(conn: &Connection, now: Timestamp) -> Result<bool> {
    if stored(conn)?.is_some_and(|ages| now.seconds_since(ages.measured_at) < EVERY_SECONDS) {
        return Ok(false);
    }
    meta::put(conn, KEY, &measure(conn, now)?)?;
    Ok(true)
}

#[derive(Serialize, Deserialize)]
struct Oldest {
    check: String,
    newest: String,
    checks: usize,
}

/// The newest promoted train generation whose evidence the hub still holds, and when it
/// started promoting. A train whose promotion was rolled back does not count.
fn shipped(conn: &Connection) -> Result<Option<(i64, i64, String)>> {
    Ok(conn
        .query_row(
            "SELECT p.train, p.generation, p.at FROM train_phases p
             JOIN train_records r ON r.id = p.train
             WHERE p.phase = 'promoting' AND r.rollback_json IS NULL
               AND EXISTS (SELECT 1 FROM train_evidence e
                           WHERE e.train = p.train AND e.generation = p.generation)
             ORDER BY p.at DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?)
}

/// Each listed check of the shipped generation `(train, generation)`, promoted at `promoted`,
/// with when it last had a verdict at a `master` (see the module documentation).
fn listed_at_master(
    conn: &Connection,
    (train, generation, promoted): (i64, i64, &str),
) -> Result<Vec<(String, String, Option<String>)>> {
    // Each lookup reads a prefix of the cache's primary key `(check_name, hash, platform)`.
    let mut select = conn.prepare(
        "WITH listed(name, hash, platform) AS (
           SELECT DISTINCT json_extract(k.value, '$.check'), json_extract(k.value, '$.hash'),
                  coalesce(json_extract(k.value, '$.platform'), '')
           FROM train_evidence e, json_each(e.evidence_json, '$.required') k
           WHERE e.train = ?1 AND e.generation = ?2
           UNION
           SELECT json_extract(k.value, '$.check'), json_extract(k.value, '$.hash'),
                  coalesce(json_extract(k.value, '$.platform'), '')
           FROM train_evidence e, json_each(e.evidence_json, '$.deferred') k
           WHERE e.train = ?1 AND e.generation = ?2)
         SELECT l.name,
                (SELECT max(r.at, ?3) FROM results r
                 WHERE r.check_name = l.name AND r.hash = l.hash AND r.platform = l.platform),
                (SELECT max(r.at) FROM results r WHERE r.check_name = l.name)
         FROM listed l",
    )?;
    let rows = select.query_map(params![train, generation, promoted], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut listed = Vec::new();
    for row in rows {
        let (check, at_master, newest) = row?;
        let family = parse::<CheckName>("check name", &check)?
            .family()
            .to_owned();
        listed.push((family, check, at_master.or(newest)));
    }
    Ok(listed)
}

/// Every check that is on, with its newest result at any input hash, for a hub that has not
/// promoted a train.
fn every_check(conn: &Connection) -> Result<Vec<(String, String, Option<String>)>> {
    let mut select = conn.prepare(
        "SELECT c.family, c.name, (SELECT max(r.at) FROM results r WHERE r.check_name = c.name)
         FROM checks c WHERE c.state = 'on' AND c.kind = 'regression'",
    )?;
    let rows = select.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Each family's oldest verdict as the result cache holds it now, the oldest family first.
pub fn measure(conn: &Connection, now: Timestamp) -> Result<VerdictAges> {
    let rows = match shipped(conn)? {
        Some((train, generation, promoted)) => {
            listed_at_master(conn, (train, generation, &promoted))?
        }
        None => every_check(conn)?,
    };
    let mut oldest: BTreeMap<String, Oldest> = BTreeMap::new();
    for (family, check, newest) in rows {
        let Some(newest) = newest else {
            continue;
        };
        let entry = oldest.entry(family).or_insert_with(|| Oldest {
            check: check.clone(),
            newest: newest.clone(),
            checks: 0,
        });
        entry.checks += 1;
        if (newest.as_str(), check.as_str()) < (entry.newest.as_str(), entry.check.as_str()) {
            entry.check = check;
            entry.newest = newest;
        }
    }
    let mut families = oldest
        .into_iter()
        .map(|(family, oldest)| {
            Ok(FamilyVerdictAge {
                family,
                check: parse::<CheckName>("check name", &oldest.check)?,
                newest: parse("time", &oldest.newest)?,
                checks: oldest.checks,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    families.sort_by(|a, b| a.newest.cmp(&b.newest).then(a.family.cmp(&b.family)));
    Ok(VerdictAges {
        measured_at: now,
        families,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub;

    #[test]
    fn each_family_names_its_check_with_the_oldest_newest_result() {
        let conn = hub::open_in_memory().unwrap();
        for (name, family, state) in [
            ("unit:a", "unit", "on"),
            ("unit:b", "unit", "on"),
            ("unit:off", "unit", "off"),
            ("unit:pruned", "unit", "on"),
            ("zeta:c", "zeta", "on"),
        ] {
            conn.execute(
                "INSERT INTO checks(name, family, kind, state, check_group)
                 VALUES (?1, ?2, 'regression', ?3, '')",
                rusqlite::params![name, family, state],
            )
            .unwrap();
        }
        let hour = |h: f64| Timestamp::EPOCH.plus_seconds(h * 3600.0).to_string();
        for (name, hash, at) in [
            ("unit:a", "1", hour(1.0)),
            ("unit:a", "2", hour(30.0)),
            ("unit:b", "1", hour(20.0)),
            ("unit:off", "1", hour(0.0)),
            ("zeta:c", "1", hour(10.0)),
        ] {
            conn.execute(
                "INSERT INTO results(check_name, hash, platform, outcome, machine, record, at,
                   last_lookup) VALUES (?1, ?2, '', 'pass', 'm-1', 1, ?3, ?3)",
                rusqlite::params![name, hash, at],
            )
            .unwrap();
        }
        let now = Timestamp::EPOCH.plus_seconds(40.0 * 3600.0);
        assert!(refresh(&conn, now).unwrap());
        assert!(!refresh(&conn, now.plus_seconds(60.0)).unwrap());
        let ages = stored(&conn).unwrap().unwrap();
        assert_eq!(ages.measured_at, now);
        let summary: Vec<_> = ages
            .families
            .iter()
            .map(|age| (age.family.as_str(), age.check.as_str(), age.checks))
            .collect();
        // `zeta:c` (10 h) is older than `unit:b` (20 h); `unit:a` last ran at 30 h, the switched
        // off check does not count, and the check with no cached result is left out.
        assert_eq!(summary, [("zeta", "zeta:c", 1), ("unit", "unit:b", 2)]);
        assert_eq!(ages.families[1].newest.to_string(), hour(20.0));
    }

    #[test]
    fn only_the_checks_the_shipped_train_listed_count_and_a_result_at_their_key_is_current() {
        let conn = hub::open_in_memory().unwrap();
        let hour = |h: f64| Timestamp::EPOCH.plus_seconds(h * 3600.0).to_string();
        conn.execute(
            "INSERT INTO train_records(id, record_json) VALUES (1, '{}')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO train_phases(train, generation, phase, at) VALUES (1, 2, 'promoting', ?1)",
            [hour(30.0)],
        )
        .unwrap();
        let key = |check: &str, hash: &str, platform: Option<&str>| serde_json::json!({"check": check, "hash": hash, "platform": platform});
        let evidence = serde_json::json!({
            "required": [key("unit:cached", "h1", None)],
            "deferred": [
                key("unit:swept", "h2", None),
                key("unit:unswept", "h3", None),
                key("zeta:mac", "m1", Some("macos")),
            ],
        });
        conn.execute(
            "INSERT INTO train_evidence(train, generation, platform, evidence_json)
             VALUES (1, 2, 'macos', ?1)",
            [evidence.to_string()],
        )
        .unwrap();
        for (name, hash, platform, at) in [
            // Stored long ago, but `master` lists this very key, so it has a verdict there.
            ("unit:cached", "h1", "", hour(1.0)),
            // Run by the sweep after the promotion.
            ("unit:swept", "h2", "", hour(35.0)),
            // Never run at `master`'s key: its newest result is at another input hash.
            ("unit:unswept", "h0", "", hour(5.0)),
            // A test that was renamed: `master` no longer lists it.
            ("unit:retired", "h9", "", hour(0.0)),
            ("zeta:mac", "m1", "macos", hour(2.0)),
        ] {
            conn.execute(
                "INSERT INTO results(check_name, hash, platform, outcome, machine, record, at,
                   last_lookup) VALUES (?1, ?2, ?3, 'pass', 'm-1', 1, ?4, ?4)",
                rusqlite::params![name, hash, platform, at],
            )
            .unwrap();
        }
        let ages = measure(&conn, Timestamp::EPOCH.plus_seconds(40.0 * 3600.0)).unwrap();
        let summary: Vec<_> = ages
            .families
            .iter()
            .map(|age| {
                (
                    age.family.as_str(),
                    age.check.as_str(),
                    age.newest.to_string(),
                    age.checks,
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                ("unit", "unit:unswept", hour(5.0), 3),
                ("zeta", "zeta:mac", hour(30.0), 1),
            ]
        );
    }
}
