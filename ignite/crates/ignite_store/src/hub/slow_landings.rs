//! Landing duration measurements for the slow-landings upkeep step.
//!
//! Reads only tickets landed in the requested window through `tickets_landed_at`, then probes
//! `records` for those tickets through `records_ticket`, so a periodic check on a large hub
//! database stays under a second.

use rusqlite::{Connection, params};
use serde::Deserialize;

use ignite_core::time::Timestamp;

use crate::Result;
use crate::hub::results::parse;

/// The pseudo-machine name for cloud sessions, and the prefix of per-session cloud machine IDs.
const CLOUD_MACHINE: &str = "cloud";
const CLOUD_MACHINE_PREFIX: &str = "cloud-";

/// Whether `machine` names a cloud session rather than a fleet machine.
pub fn is_cloud_machine(machine: &str) -> bool {
    machine == CLOUD_MACHINE || machine.starts_with(CLOUD_MACHINE_PREFIX)
}

/// One landed ticket's measured time from its first landing record after claim to `landed_at`.
#[derive(Clone, Debug)]
pub struct LandingSample {
    pub ticket: String,
    pub machine: String,
    pub is_cloud: bool,
    pub landed_at: Timestamp,
    pub minutes: f64,
}

/// Total `wall_s + queued_s` recorded under one check family or `land:` wait in each period.
#[derive(Clone, Debug)]
pub struct FamilyTotals {
    pub family: String,
    pub baseline_s: f64,
    pub recent_s: f64,
}

/// One ticket that landed commits touching `ignite/`, `ignite.toml` or `ignite/checks/`.
#[derive(Clone, Debug)]
pub struct IgniteCommit {
    pub ticket: String,
    pub landed_at: Timestamp,
    pub commits: Vec<String>,
}

/// Measured landings whose `landed_at` falls in `[since, until]`.
///
/// Each ticket's duration runs from the start of its first `class = 'land'` record (`at` minus
/// `wall_s` and `queued_s`) after `claimed_at` (when `claimed_at` precedes `landed_at`) to
/// `landed_at`. Tickets with no matching landing record are omitted.
pub fn samples(
    conn: &Connection,
    since: Timestamp,
    until: Timestamp,
) -> Result<Vec<LandingSample>> {
    let mut statement = conn.prepare(
        "WITH landed AS MATERIALIZED (
             SELECT id, machine, claimed_at, landed_at
             FROM tickets
             WHERE landed_at IS NOT NULL
               AND landed_at >= ?1
               AND landed_at <= ?2
         )
         SELECT l.id,
                COALESCE(l.machine, MAX(r.machine)) AS machine,
                l.landed_at,
                MIN(julianday(r.at) * 86400.0 - r.wall_s - r.queued_s) AS start_s,
                julianday(l.landed_at) * 86400.0 AS end_s
         FROM landed l
         CROSS JOIN records r ON r.ticket = l.id
         WHERE r.class = 'land'
           AND r.at <= l.landed_at
           AND (l.claimed_at IS NULL OR l.claimed_at > l.landed_at OR r.at >= l.claimed_at)
         GROUP BY l.id
         ORDER BY l.landed_at, l.id",
    )?;
    let rows = statement
        .query_map(params![since.to_string(), until.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, f64>(3)?,
                row.get::<_, f64>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter()
        .map(|(ticket, machine, landed_at, start_s, end_s)| {
            let is_cloud = is_cloud_machine(&machine);
            Ok(LandingSample {
                ticket,
                machine,
                is_cloud,
                landed_at: parse("landed_at", &landed_at)?,
                minutes: ((end_s - start_s) / 60.0).max(0.0),
            })
        })
        .collect()
}

/// Per-family and `land:` wait seconds (`wall_s + queued_s`) across measured landings in
/// `[since, recent_start)` (baseline) and `[recent_start, until]` (recent).
///
/// Excludes `cached` (no work ran) and `disk-sample` (whole-command wall time recorded beside
/// its parts).
pub fn family_totals(
    conn: &Connection,
    since: Timestamp,
    recent_start: Timestamp,
    until: Timestamp,
) -> Result<Vec<FamilyTotals>> {
    let mut statement = conn.prepare(
        "WITH landed AS MATERIALIZED (
             SELECT id, claimed_at, landed_at
             FROM tickets
             WHERE landed_at IS NOT NULL
               AND landed_at >= ?1
               AND landed_at <= ?2
         )
         SELECT r.family,
                SUM(CASE WHEN l.landed_at < ?3 THEN r.wall_s + r.queued_s ELSE 0.0 END),
                SUM(CASE WHEN l.landed_at >= ?3 THEN r.wall_s + r.queued_s ELSE 0.0 END)
         FROM landed l
         CROSS JOIN records r ON r.ticket = l.id
         WHERE r.class = 'land'
           AND r.family IS NOT NULL
           AND r.verb NOT IN ('cached', 'disk-sample')
           AND r.at <= l.landed_at
           AND (l.claimed_at IS NULL OR l.claimed_at > l.landed_at OR r.at >= l.claimed_at)
         GROUP BY r.family",
    )?;
    let rows = statement
        .query_map(
            params![
                since.to_string(),
                until.to_string(),
                recent_start.to_string()
            ],
            |row| {
                Ok(FamilyTotals {
                    family: row.get(0)?,
                    baseline_s: row.get(1)?,
                    recent_s: row.get(2)?,
                })
            },
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

#[derive(Deserialize)]
struct LandedPayload {
    #[serde(default)]
    commits: Vec<String>,
    #[serde(default)]
    files: Vec<String>,
}

/// Landings in `[since, until]` whose recorded file list touches `ignite/`, `ignite.toml` or
/// `ignite/checks/`.
pub fn ignite_commits(
    conn: &Connection,
    since: Timestamp,
    until: Timestamp,
) -> Result<Vec<IgniteCommit>> {
    let mut statement = conn.prepare(
        "SELECT id, landed_at, landed
         FROM tickets
         WHERE landed_at IS NOT NULL
           AND landed_at >= ?1
           AND landed_at <= ?2
           AND landed IS NOT NULL
         ORDER BY landed_at DESC, id",
    )?;
    let rows = statement
        .query_map(params![since.to_string(), until.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut out = Vec::new();
    for (ticket, landed_at, landed) in rows {
        let Ok(payload) = serde_json::from_str::<LandedPayload>(&landed) else {
            continue;
        };
        if payload.commits.is_empty() {
            continue;
        }
        let touches_ignite = payload
            .files
            .iter()
            .any(|path| path == "ignite.toml" || path.starts_with("ignite/"));
        if !touches_ignite {
            continue;
        }
        out.push(IgniteCommit {
            ticket,
            landed_at: parse("landed_at", &landed_at)?,
            commits: payload.commits,
        });
    }
    Ok(out)
}

/// Whether any ticket that is not closed carries `category` as its fault category.
pub fn has_open_category(conn: &Connection, category: &str) -> Result<bool> {
    let found: i64 = conn.query_row(
        "SELECT EXISTS(
             SELECT 1 FROM tickets
             WHERE status != 'closed'
               AND json_extract(metadata, '$.ignite_fault.category') = ?1
         )",
        [category],
        |row| row.get(0),
    )?;
    Ok(found != 0)
}
