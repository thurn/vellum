//! The seconds each running verb has waited so far, by cause, kept across daemon restarts.

use rusqlite::{Connection, params};

use crate::Result;

pub fn get(conn: &Connection, handle: &str) -> Result<Vec<(String, f64)>> {
    let mut statement =
        conn.prepare("SELECT cause, seconds FROM verb_waits WHERE handle = ?1 ORDER BY cause")?;
    let waits = statement
        .query_map([handle], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(waits)
}

/// Records the verb's waits, each total replacing the one recorded for its cause.
pub fn set(conn: &Connection, handle: &str, waits: &[(String, f64)]) -> Result<()> {
    let transaction = conn.unchecked_transaction()?;
    for (cause, seconds) in waits {
        transaction.execute(
            "INSERT OR REPLACE INTO verb_waits (handle, cause, seconds) VALUES (?1, ?2, ?3)",
            params![handle, cause, seconds],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

pub fn delete(conn: &Connection, handle: &str) -> Result<()> {
    conn.execute("DELETE FROM verb_waits WHERE handle = ?1", [handle])?;
    Ok(())
}
