//! The `refusals` part of `GET /ledger?part=cloud`: why the landings of every machine that ended
//! in the period without landing did, and the ten families whose checks refused the most of them.
//!
//! It reads the `land-refusal` record that each such landing leaves (see
//! `ignite_core::protocol::hub::LAND_REFUSAL`) through an index of only those records. A landing
//! that was tried three times and refused each time counts three times.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{Connection, params};
use serde_json::json;

use ignite_core::protocol::hub::LandRefusal;

use super::{Lines, Period};

/// `at` is compared as text, in the format the records are stored in, so the index serves it. The
/// verb is spelled out because SQLite uses a partial index only for its literal condition.
pub(super) const REFUSALS_SQL: &str = "SELECT COALESCE(family, 'other'), refusal FROM records \
    WHERE verb = 'land-refusal' AND at >= strftime('%Y-%m-%dT%H:%M:%fZ', ?1, ?2) AND at <= ?1";

/// The families listed.
const FAMILIES: usize = 10;

/// How often one family's checks refused a landing.
#[derive(Default)]
struct Count {
    refused: usize,
    /// The refusals in which every failed check of the family also failed at the base.
    at_base: usize,
}

pub(super) fn report(conn: &Connection, period: &Period) -> Result<Lines, String> {
    let mut statement = conn.prepare(REFUSALS_SQL).map_err(|e| e.to_string())?;
    let rows = statement
        .query_map(params![period.now, period.since], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<String>>(1)?))
        })
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| e.to_string())?;
    let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
    let mut families: BTreeMap<String, Count> = BTreeMap::new();
    let total = rows.len();
    for (reason, refusal) in rows {
        *reasons.entry(reason).or_default() += 1;
        let refusal: LandRefusal = refusal
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let own: BTreeSet<&str> = refusal
            .checks
            .iter()
            .filter(|check| !refusal.fails_at_base.contains(check))
            .map(|check| family(check))
            .collect();
        let all: BTreeSet<&str> = refusal.checks.iter().map(|check| family(check)).collect();
        for name in all {
            let count = families.entry(name.to_owned()).or_default();
            count.refused += 1;
            count.at_base += usize::from(!own.contains(name));
        }
    }
    let mut reasons: Vec<_> = reasons.into_iter().collect();
    reasons.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let mut families: Vec<_> = families.into_iter().collect();
    families.sort_by_key(|(_, count)| std::cmp::Reverse(count.refused));
    families.truncate(FAMILIES);

    let mut lines = vec![format!("{total} refusals")];
    lines.extend(
        reasons
            .iter()
            .map(|(reason, count)| format!("{count:5}  {reason}")),
    );
    if !families.is_empty() {
        lines.push("families that refused the most landings:".to_owned());
    }
    lines.extend(families.iter().map(|(name, count)| {
        format!(
            "{:5}  {name}, {} of them only for checks that also fail at the base",
            count.refused, count.at_base
        )
    }));
    let data = json!({
        "refusals": total,
        "reasons": reasons.iter().map(|(reason, count)| json!({
            "reason": reason, "refusals": count,
        })).collect::<Vec<_>>(),
        "families": families.iter().map(|(name, count)| json!({
            "family": name, "refusals": count.refused, "fails_at_base": count.at_base,
        })).collect::<Vec<_>>(),
    });
    Ok((lines, data))
}

/// The family of a failed check, or the product that did not build.
fn family(check: &str) -> &str {
    check.split_once(':').map_or(check, |(family, _)| family)
}
