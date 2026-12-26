//! The seconds each running verb has waited so far, by cause, kept across daemon restarts.

use rusqlite::{Connection, params};

use super::rows::VerbWait;
use crate::Result;

pub fn get(conn: &Connection, handle: &str) -> Result<Vec<VerbWait>> {
    let mut statement = conn.prepare(
        "SELECT cause, seconds, intervals FROM verb_waits WHERE handle = ?1 ORDER BY cause",
    )?;
    let waits = statement
        .query_map([handle], |row| {
            Ok(VerbWait {
                handle: handle.to_owned(),
                cause: row.get(0)?,
                seconds: row.get(1)?,
                intervals: row.get(2)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(waits)
}

/// Records the verb's waits, each total replacing the one recorded for its cause.
pub fn set(conn: &Connection, waits: &[VerbWait]) -> Result<()> {
    let transaction = conn.unchecked_transaction()?;
    for wait in waits {
        transaction.execute(
            "INSERT OR REPLACE INTO verb_waits (handle, cause, seconds, intervals) VALUES (?1, ?2, ?3, ?4)",
            params![wait.handle, wait.cause, wait.seconds, wait.intervals],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

pub fn delete(conn: &Connection, handle: &str) -> Result<()> {
    conn.execute("DELETE FROM verb_waits WHERE handle = ?1", [handle])?;
    Ok(())
}
