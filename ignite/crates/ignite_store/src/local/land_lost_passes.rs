//! The passes a ticket's landing on the exact tip lost to a moved tip. When the next rebase
//! conflicts, the worker resolves it and runs `ignite land` again, in a cloud container as a
//! process of its own, so the new landing finds here that it already waited.

use rusqlite::{Connection, OptionalExtension, params};

use crate::Result;

/// How many passes `ticket` lost, and the seconds the longest of them took; `None` when none
/// were lost at or after `since`, in milliseconds.
pub fn get(conn: &Connection, ticket: &str, since: i64) -> Result<Option<(u32, f64)>> {
    Ok(conn
        .query_row(
            "SELECT lost, seconds FROM land_lost_passes WHERE ticket = ?1 AND at >= ?2",
            params![ticket, since],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

/// Remembers that `ticket` has lost `lost` passes of up to `seconds` seconds, the last at `at`
/// milliseconds.
pub fn record(conn: &Connection, ticket: &str, lost: u32, seconds: f64, at: i64) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO land_lost_passes (ticket, lost, seconds, at) \
         VALUES (?1, ?2, ?3, ?4)",
        params![ticket, lost, seconds, at],
    )?;
    Ok(())
}

/// Forgets `ticket`'s lost passes.
pub fn forget(conn: &Connection, ticket: &str) -> Result<()> {
    conn.execute("DELETE FROM land_lost_passes WHERE ticket = ?1", [ticket])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::open_in_memory;

    #[test]
    fn a_ticket_keeps_its_lost_passes_until_forgotten_or_too_old() {
        let conn = open_in_memory().unwrap();
        record(&conn, "T1", 1, 600.0, 10).unwrap();
        record(&conn, "T1", 2, 646.0, 20).unwrap();
        assert_eq!(get(&conn, "T1", 20).unwrap(), Some((2, 646.0)));
        assert_eq!(get(&conn, "T1", 21).unwrap(), None);
        assert_eq!(get(&conn, "T2", 0).unwrap(), None);
        forget(&conn, "T1").unwrap();
        assert_eq!(get(&conn, "T1", 0).unwrap(), None);
    }
}
