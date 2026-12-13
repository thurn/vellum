//! The private and cloud routes share the same fix history and compatibility rules.

use super::{Response, failure, store_failure};
use ignite_core::protocol::hub::FixSource;
use ignite_core::time::Timestamp;
use ignite_store::hub::fix_outcomes;
use rusqlite::Connection;
use serde_json::json;

/// The recent outcomes of one check by name, or of all checks for scoring
/// (`GET /checks/fix-outcomes`, which the cloud listener's route of that path also answers).
pub(crate) fn fixes(
    conn: &Connection,
    query: &[(String, String)],
    now: Timestamp,
) -> Result<Response, Response> {
    let check = query
        .iter()
        .find(|(key, _)| key == "check")
        .map(|(_, value)| value.parse())
        .transpose()
        .map_err(|error| failure(400, &format!("{error}")))?;
    let products = query
        .iter()
        .any(|(key, value)| key == "outcome" && value == "product");
    let mut fixes = if products && check.is_none() {
        fix_outcomes::products(conn)
    } else {
        let since = now.plus_seconds(-fix_outcomes::HISTORY_DAYS * 86_400.0);
        fix_outcomes::between(conn, since, now, check.as_ref())
    }
    .map_err(|error| store_failure(&error))?;
    // Older daemons reject the entire response on an unknown source. New clients can
    // ask for gate history even before their hub upgrades, as old hubs ignore extra keys.
    if !query.iter().any(|(k, v)| k == "include_gate" && v == "1") {
        fixes.retain(|fix| fix.source != FixSource::Gate);
    }
    Ok(Response::json(200, &json!(fixes)))
}
