//! Each check family's oldest `master` verdict, measured by upkeep once an hour and kept in the
//! metadata table. `GET /fleet`, `ignite train show` and the dashboard's Trains page show it.
//!
//! A train requires only its forced and best-valued checks and defers the rest, which the
//! verifiers and helpers run at the shipped `master` afterwards. No check should go more than a
//! day without a verdict at some `master`. The figure is measured over the checks the newest
//! promoted train listed at its head, the shipped `master`: the keys its last generation's
//! evidence required or deferred, on every platform. A check with a stored result at its exact
//! key there has a verdict at that `master`, from the later of the result's storing and the
//! promotion. One without has the later of its verdict at an earlier retained promoted train
//! (where its exact key had a stored result) and its newest result at any input hash. For each
//! family the figure names the check that has waited longest. A check absent from the
//! preceding listing could not run in that sweep. Its wait starts when it returns, even
//! if the cache holds a much older result for the same name.
//!
//! Without checking earlier retained promoted trains, a newly promoted train that changed a
//! deferred check's inputs immediately dated that check from when its previous input hash was
//! first stored — even days earlier — instead of from the previous train's promotion that had
//! reused that cached result hours before.
//!
//! The hub keeps the evidence of only the two newest promoted trains (see `train::retention`),
//! so a check whose inputs changed in the older one, and that no sweep has run since, has no
//! verdict in either. The previous measurement still bounds its wait: every check it counted
//! had a verdict no older than its family's oldest, so no check is dated before that. On
//! December 25 the `pytest` checks had a verdict at the train promoted at 5:53 PM Pacific the
//! day before. The next train changed a module most of them import, and once the train after it
//! was promoted the figure fell back to a result from 2:21 AM. It showed 24.6 hours for a wait
//! of 9 and filed a ticket.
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

use std::collections::{BTreeMap, HashMap};

use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use ignite_core::ids::CheckName;
use ignite_core::time::Timestamp;
use ignite_core::tipround::shared::train::{FamilyVerdictAge, VerdictAges};

use super::meta;
use super::results::parse;
use crate::Result;

/// The metadata key that holds the last [`VerdictAges`].
const KEY: &str = "family_verdict_ages";

// A generated check with a two-day-old cached result triggered an alert 27 minutes after
// promotion. Remember when it became eligible until it runs, even after the hub prunes the
// train evidence that showed the gap. Only checks whose cache predates their return need this.
const WAITS: &str = "verdict_waits";
type Waits = Vec<((String, String), String)>;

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
    let mut waits = Vec::new();
    let ages = measure_with_waits(conn, now, &mut waits)?;
    meta::put(conn, WAITS, &waits)?;
    meta::put(conn, KEY, &ages)?;
    Ok(true)
}

#[derive(Serialize, Deserialize)]
struct Oldest {
    check: String,
    newest: String,
    checks: usize,
}

/// The promoted train generations whose evidence the hub still holds, newest first, with when
/// each started promoting. A train whose promotion was rolled back does not count.
fn shipped(conn: &Connection) -> Result<Vec<(i64, i64, String)>> {
    let mut select = conn.prepare(
        "SELECT p.train, p.generation, p.at FROM train_phases p
         JOIN train_records r ON r.id = p.train
         WHERE p.phase = 'promoting' AND r.rollback_json IS NULL
           AND EXISTS (SELECT 1 FROM train_evidence e
                       WHERE e.train = p.train AND e.generation = p.generation)
         ORDER BY p.at DESC",
    )?;
    let rows = select.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The keys that generation `?2` of train `?1` listed, required or deferred. Evidence stored
/// before `train_deferred` existed holds its deferred keys itself.
const LISTED: &str = "WITH keys(value) AS (
       SELECT k.value FROM train_evidence e, json_each(e.evidence_json, '$.required') k
       WHERE e.train = ?1 AND e.generation = ?2
       UNION ALL
       SELECT k.value FROM train_evidence e, json_each(e.evidence_json, '$.deferred') k
       WHERE e.train = ?1 AND e.generation = ?2
       UNION ALL
       SELECT k.value FROM train_deferred d, json_each(d.keys_json) k
       WHERE d.train = ?1 AND d.generation = ?2),
     listed(name, hash, platform) AS (
       SELECT DISTINCT json_extract(value, '$.check'), json_extract(value, '$.hash'),
              coalesce(json_extract(value, '$.platform'), '')
       FROM keys)";

type ListedResult = (String, String, Option<String>, Option<String>);

/// Read the name, platform, exact verdict and newest cached result for each listed key.
fn current_results(conn: &Connection, shipped: &(i64, i64, String)) -> Result<Vec<ListedResult>> {
    let (train, generation, promoted) = shipped;
    // Each lookup reads a prefix of the cache's primary key `(check_name, hash, platform)`.
    let mut select = conn.prepare(&format!(
        "{LISTED}
         SELECT l.name, l.platform,
                (SELECT max(r.at, ?3) FROM results r
                 WHERE r.check_name = l.name AND r.hash = l.hash AND r.platform = l.platform),
                (SELECT max(r.at) FROM results r WHERE r.check_name = l.name)
         FROM listed l"
    ))?;
    let rows = select.query_map(params![train, generation, promoted], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<String>>(3)?,
        ))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Each listed check of the newest shipped generation `shipped[0]`, with when it last had a
/// verdict at a `master` (see the module documentation). Checks without a result yet at the
/// newest shipped generation's key also check earlier retained promoted generations in
/// `shipped[1..]`.
fn listed_at_master(
    conn: &Connection,
    shipped: &[(i64, i64, String)],
    waits: &mut Waits,
) -> Result<Vec<(String, String, Option<String>)>> {
    let current = current_results(conn, &shipped[0])?;
    let mut missing: HashMap<_, _> = current
        .iter()
        .enumerate()
        .filter(|(_, (_, _, at_master, newest))| at_master.is_none() && newest.is_some())
        .map(|(i, (name, platform, _, _))| ((name.as_str(), platform.as_str()), i))
        .collect();
    let mut starts: HashMap<_, _> = meta::get::<Waits>(conn, WAITS)?
        .unwrap_or_default()
        .into_iter()
        .collect();
    let mut earlier = vec![None; current.len()];
    if !missing.is_empty() && shipped.len() > 1 {
        let mut prev = conn.prepare(&format!(
            "{LISTED}
             SELECT l.name, l.platform,
                    (SELECT max(r.at, ?3) FROM results r
                     WHERE r.check_name = l.name AND r.hash = l.hash AND r.platform = l.platform)
             FROM listed l"
        ))?;
        for pair in shipped.windows(2) {
            let (prev_train, prev_gen, prev_promoted) = &pair[1];
            let mut seen = vec![false; current.len()];
            let prev_rows =
                prev.query_map(params![prev_train, prev_gen, prev_promoted], |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<String>>(2)?,
                    ))
                })?;
            for row in prev_rows {
                let (name, platform, at_master) = row?;
                if let Some(&i) = missing.get(&(name.as_str(), platform.as_str())) {
                    seen[i] = true;
                    earlier[i] = earlier[i].take().max(at_master);
                }
            }
            // Walk back only through consecutive listings of the same name and platform.
            // A changed input hash alone never starts a new wait.
            missing.retain(|&(name, platform), i| {
                if !seen[*i] {
                    starts.insert((name.to_owned(), platform.to_owned()), pair[0].2.clone());
                }
                seen[*i]
            });
            if missing.is_empty() {
                break;
            }
        }
    }
    drop(missing);
    let mut listed = Vec::with_capacity(current.len());
    for ((check, platform, at_master, newest), previous) in current.into_iter().zip(earlier) {
        let family = parse::<CheckName>("check name", &check)?
            .family()
            .to_owned();
        let verdict = at_master.or_else(|| {
            let latest = previous.max(newest)?;
            let key = (check.clone(), platform);
            if let Some(start) = starts.remove(&key)
                && start > latest
            {
                waits.push((key, start.clone()));
                return Some(start);
            }
            Some(latest)
        });
        listed.push((family, check, verdict));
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
    measure_with_waits(conn, now, &mut Vec::new())
}

fn measure_with_waits(conn: &Connection, now: Timestamp, waits: &mut Waits) -> Result<VerdictAges> {
    let shipped = shipped(conn)?;
    let rows = if shipped.is_empty() {
        every_check(conn)?
    } else {
        listed_at_master(conn, &shipped, waits)?
    };
    // Every check of a family had a verdict at least this new when upkeep last measured, though
    // the evidence that showed it may be pruned since.
    let floors: HashMap<String, String> = stored(conn)?
        .into_iter()
        .flat_map(|ages| ages.families)
        .map(|age| (age.family, age.newest.to_string()))
        .collect();
    let mut oldest: BTreeMap<String, Oldest> = BTreeMap::new();
    for (family, check, newest) in rows {
        let Some(mut newest) = newest else {
            continue;
        };
        if let Some(floor) = floors.get(&family)
            && *floor > newest
        {
            newest.clone_from(floor);
        }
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
            // A row written before the deferred keys had a table of their own.
            "deferred": [key("unit:swept", "h2", None)],
        });
        let deferred = serde_json::json!([
            key("unit:unswept", "h3", None),
            key("zeta:mac", "m1", Some("macos")),
        ]);
        conn.execute(
            "INSERT INTO train_deferred(train, generation, platform, keys_json)
             VALUES (1, 2, 'macos', ?1)",
            [deferred.to_string()],
        )
        .unwrap();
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

    #[test]
    fn a_newly_promoted_train_that_changes_a_deferred_check_keeps_its_previous_master_verdict() {
        let conn = hub::open_in_memory().unwrap();
        let hour = |h: f64| Timestamp::EPOCH.plus_seconds(h * 3600.0).to_string();
        for train in [1, 2] {
            conn.execute(
                "INSERT INTO train_records(id, record_json) VALUES (?1, '{}')",
                [train],
            )
            .unwrap();
        }
        for (train, at) in [(1, hour(30.0)), (2, hour(36.0))] {
            conn.execute(
                "INSERT INTO train_phases(train, generation, phase, at) VALUES (?1, 1, 'promoting', ?2)",
                params![train, at],
            )
            .unwrap();
        }
        let key = |check: &str, hash: &str| serde_json::json!({"check": check, "hash": hash, "platform": null});
        // Train 1 listed `unit:reused` at `h1` (cached since hour 1, so it had a verdict at
        // master at hour 30). Train 2 changed its inputs to `h2` and deferred it.
        let train_1 = serde_json::json!({
            "required": [],
            "deferred": [key("unit:reused", "h1")],
        });
        let train_2 = serde_json::json!({
            "required": [],
            "deferred": [key("unit:reused", "h2")],
        });
        conn.execute(
            "INSERT INTO train_evidence(train, generation, platform, evidence_json)
             VALUES (1, 1, 'macos', ?1), (2, 1, 'macos', ?2)",
            params![train_1.to_string(), train_2.to_string()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO results(check_name, hash, platform, outcome, machine, record, at,
               last_lookup) VALUES ('unit:reused', 'h1', '', 'pass', 'm-1', 1, ?1, ?1)",
            [hour(1.0)],
        )
        .unwrap();

        let ages = measure(&conn, Timestamp::EPOCH.plus_seconds(37.0 * 3600.0)).unwrap();
        assert_eq!(ages.families.len(), 1);
        assert_eq!(ages.families[0].family, "unit");
        assert_eq!(ages.families[0].check.as_str(), "unit:reused");
        // Dated from train 1's promotion (hour 30, 7 h ago), not from when `h1` was first
        // stored (hour 1, 36 h ago).
        assert_eq!(ages.families[0].newest.to_string(), hour(30.0));
    }

    #[test]
    fn a_returning_check_waits_from_its_promotion_even_after_the_gap_is_pruned() {
        let conn = hub::open_in_memory().unwrap();
        let hour = |h: f64| Timestamp::EPOCH.plus_seconds(h * 3600.0);
        for name in ["unit:returning", "slow:continuous"] {
            conn.execute(
                "INSERT INTO results(check_name, hash, platform, outcome, machine, record, at,
                 last_lookup) VALUES (?1, 'old', '', 'pass', 'm-1', 1, ?2, ?2)",
                params![name, hour(1.0).to_string()],
            )
            .unwrap();
        }
        for train in 1..=3 {
            let mut deferred = vec![serde_json::json!({"check": "slow:continuous", "hash": "new"})];
            if train > 1 {
                deferred.push(serde_json::json!({"check": "unit:returning", "hash": "new"}));
            }
            conn.execute(
                "INSERT INTO train_records(id, record_json) VALUES (?1, '{}')",
                [train],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO train_phases(train, generation, phase, at) VALUES (?1, 1, 'promoting', ?2)",
                params![train, hour(24.0 + 6.0 * f64::from(train)).to_string()],
            ).unwrap();
            conn.execute(
                "INSERT INTO train_evidence(train, generation, platform, evidence_json)
                 VALUES (?1, 1, 'macos', ?2)",
                params![
                    train,
                    serde_json::json!({"required": [], "deferred": deferred}).to_string()
                ],
            )
            .unwrap();
            if train == 2 {
                refresh(&conn, hour(37.0)).unwrap();
                let ages = stored(&conn).unwrap().unwrap();
                assert_eq!(ages.families[1].newest, hour(36.0));
                conn.execute("DELETE FROM train_evidence WHERE train = 1", [])
                    .unwrap();
            }
        }
        refresh(&conn, hour(61.0)).unwrap();
        let ages = stored(&conn).unwrap().unwrap();
        assert_eq!(ages.families[0].check.as_str(), "slow:continuous");
        assert_eq!(ages.families[0].newest, hour(1.0));
        assert_eq!(ages.families[1].check.as_str(), "unit:returning");
        assert_eq!(ages.families[1].newest, hour(36.0));

        conn.execute(
            "UPDATE results SET hash = 'new', at = ?1 WHERE check_name = 'unit:returning'",
            [hour(62.0).to_string()],
        )
        .unwrap();
        refresh(&conn, hour(63.0)).unwrap();
        assert_eq!(
            stored(&conn).unwrap().unwrap().families[1].newest,
            hour(62.0)
        );
        assert!(
            meta::get::<Waits>(&conn, WAITS)
                .unwrap()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn a_verdict_at_a_train_whose_evidence_is_pruned_still_counts() {
        let conn = hub::open_in_memory().unwrap();
        let hour = |h: f64| Timestamp::EPOCH.plus_seconds(h * 3600.0);
        let store = |hash: &str, at: Timestamp| {
            conn.execute(
                "INSERT INTO results(check_name, hash, platform, outcome, machine, record, at,
                 last_lookup) VALUES ('unit:deferred', ?1, '', 'pass', 'm-1', 1, ?2, ?2)",
                params![hash, at.to_string()],
            )
            .unwrap();
        };
        let oldest = |now: f64| {
            refresh(&conn, hour(now)).unwrap();
            stored(&conn).unwrap().unwrap().families[0].newest
        };
        // Train 1 reused a result from hour 1. Train 2 changed the check's inputs, and trains 2
        // and 3 both deferred it.
        store("old", hour(1.0));
        for (train, hash) in [(1, "old"), (2, "new"), (3, "new")] {
            conn.execute(
                "INSERT INTO train_records(id, record_json) VALUES (?1, '{}')",
                [train],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO train_phases(train, generation, phase, at)
                 VALUES (?1, 1, 'promoting', ?2)",
                params![train, hour(14.0 + 4.0 * f64::from(train)).to_string()],
            )
            .unwrap();
            let deferred = serde_json::json!([{"check": "unit:deferred", "hash": hash}]);
            conn.execute(
                "INSERT INTO train_evidence(train, generation, platform, evidence_json)
                 VALUES (?1, 1, 'macos', ?2)",
                params![
                    train,
                    serde_json::json!({"required": [], "deferred": deferred}).to_string()
                ],
            )
            .unwrap();
            if train == 2 {
                assert_eq!(oldest(23.0), hour(18.0));
            }
        }
        conn.execute("DELETE FROM train_evidence WHERE train = 1", [])
            .unwrap();
        // The check has waited since train 1's promotion, not since hour 1.
        assert_eq!(oldest(27.0), hour(18.0));
        // It keeps waiting from there until it runs.
        assert_eq!(oldest(43.0), hour(18.0));
        store("new", hour(44.0));
        assert_eq!(oldest(45.0), hour(44.0));
    }
}
