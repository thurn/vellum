//! Ended provider holds that can overlap a worker's wait for its next turn.

use ignite_core::time::Timestamp;
use rusqlite::{Connection, params};

use crate::Result;

use super::rows::CliHoldInterval;

/// Saves the active hold before its row is cleared in the same transaction.
/// Keep history while an existing slot could still report it, including a turn
/// recorded just before the wait records are queued.
pub fn archive(conn: &Connection, app: &str, now: Timestamp) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO cli_hold_history (app, ended_at, since, reason, message)
         SELECT app, ?2, since, reason, COALESCE(message, '') FROM cli_holds
         WHERE app = ?1 AND since IS NOT NULL AND since < ?2",
        params![app, now.to_string()],
    )?;
    conn.execute(
        "DELETE FROM cli_hold_history
         WHERE app = ?1 AND ended_at <= MIN(
             COALESCE((SELECT MIN(since) FROM cli_slots
                       WHERE app = ?1 AND session IS NOT NULL), ?2), ?2)",
        params![app, now.plus_seconds(-24.0 * 3600.0).to_string()],
    )?;
    Ok(())
}

/// The provider holds that overlapped this wait, in chronological order.
pub fn overlapping(
    conn: &Connection,
    app: &str,
    after: Timestamp,
    before: Timestamp,
) -> Result<Vec<CliHoldInterval>> {
    let mut statement = conn.prepare(
        "SELECT app, ended_at, since, reason, message FROM cli_hold_history
         WHERE app = ?1 AND ended_at > ?2 AND since < ?3 ORDER BY since, ended_at",
    )?;
    let rows = statement.query_map(params![app, after.to_string(), before.to_string()], |row| {
        Ok(CliHoldInterval {
            app: row.get(0)?,
            ended_at: row.get(1)?,
            since: row.get(2)?,
            reason: row.get(3)?,
            message: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
