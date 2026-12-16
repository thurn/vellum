//! Each check family's oldest `master` verdict, measured by upkeep once an hour and kept in the
//! metadata table. `GET /fleet`, `ignite train show` and the dashboard's Trains page show it.
//!
//! A train requires only its forced and best-valued checks and defers the rest, which the
//! verifiers run at the shipped `master` afterwards. No check should go more than a day without
//! a verdict at some `master`. For each family, the figure names the check that is on whose
//! newest result, at any input hash and on any platform, is oldest, so a reader can see that the
//! bound holds. Finding it reads every result the cache holds for the family's checks, which is
//! millions of rows for the largest families, so it is measured hourly as `startups` is and never
//! on a request.
//!
//! A check whose results the cache has all pruned, because nobody looked any of them up for
//! three days (`results::KEEP_DAYS`), is not counted: the cache cannot say when it last ran.

use std::collections::BTreeMap;

use rusqlite::Connection;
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

/// Each family's oldest verdict as the result cache holds it now, the oldest family first.
pub fn measure(conn: &Connection, now: Timestamp) -> Result<VerdictAges> {
    // Each lookup reads a prefix of the cache's primary key `(check_name, hash, platform)`.
    let mut select = conn.prepare(
        "SELECT c.family, c.name, (SELECT max(r.at) FROM results r WHERE r.check_name = c.name)
         FROM checks c WHERE c.state = 'on' AND c.kind = 'regression'",
    )?;
    let rows = select.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
        ))
    })?;
    let mut oldest: BTreeMap<String, Oldest> = BTreeMap::new();
    for row in rows {
        let (family, check, newest) = row?;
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
}
