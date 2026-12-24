//! The keys a generation deferred, stored apart from the rest of its evidence.
//!
//! A verifier's report lists every key past the `[train] verify_minutes` budget. On train 35
//! (December 24, 2026) that was 834,917 keys in a row of 170 MB, beside 2,346 required ones, and
//! every request about the train read and decoded all of it. So `train_evidence` holds a report
//! without its deferred keys, which go to `train_deferred`. Rows written before that table
//! existed still hold them inline.
//!
//! [`super::evidence`] leaves the keys out. The hub sends evidence to a verifier without them
//! too, and a verifier that stops before it has listed anything sends that evidence back, so a
//! report that defers nothing leaves the stored keys as they are. The one change it can make is
//! to require some of them.

use std::collections::HashSet;

use ignite_core::protocol::hub::ResultKey;
use ignite_core::tipround::shared::train::Evidence;
use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{decode, json, sql_id};
use crate::Result;

fn stored(conn: &Connection, report: &Evidence) -> Result<Option<Vec<ResultKey>>> {
    conn.query_row(
        "SELECT keys_json FROM train_deferred WHERE train=?1 AND generation=?2 AND platform=?3",
        params![
            sql_id(report.pin.train.0)?,
            sql_id(report.pin.generation)?,
            report.platform.as_str()
        ],
        |row| row.get::<_, String>(0),
    )
    .optional()?
    .map(|text| decode(&text))
    .transpose()
}

/// Stores the keys `report` defers. Returns the platform's deferred keys, or `None` when they
/// are the ones already stored. `grew` says that the report requires more keys than the stored
/// evidence did, which is when a stored key may have become required.
pub(super) fn save(
    tx: &Transaction<'_>,
    report: &Evidence,
    grew: bool,
) -> Result<Option<Vec<ResultKey>>> {
    let keys = if report.deferred.is_empty() {
        if !grew {
            return Ok(None);
        }
        let Some(mut keys) = stored(tx, report)? else {
            return Ok(None);
        };
        let before = keys.len();
        let required: HashSet<_> = report.required.iter().collect();
        keys.retain(|key| !required.contains(key));
        if keys.len() == before {
            return Ok(None);
        }
        keys
    } else {
        report.deferred.clone()
    };
    // A verifier repeats the same keys in each report, and writing them again would put another
    // 100 MB in the write-ahead log.
    tx.execute(
        "INSERT INTO train_deferred(train,generation,platform,keys_json) VALUES(?1,?2,?3,?4)
         ON CONFLICT(train,generation,platform) DO UPDATE SET keys_json=excluded.keys_json
         WHERE keys_json<>excluded.keys_json",
        params![
            sql_id(report.pin.train.0)?,
            sql_id(report.pin.generation)?,
            report.platform.as_str(),
            json(&keys)?
        ],
    )?;
    Ok(Some(keys))
}

/// Adds to each of `reports` the keys its platform deferred.
pub(super) fn attach(conn: &Connection, reports: &mut [Evidence]) -> Result<()> {
    for report in reports {
        if let Some(keys) = stored(conn, report)? {
            report.deferred = keys;
        }
    }
    Ok(())
}
