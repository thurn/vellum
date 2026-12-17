//! The checks a ticket's last landing gate refused it for, as failures the change caused, and
//! the commit that gate ran on. Each `ignite land` runs in a process of its own, so the next
//! landing of the ticket finds them here and runs them alone before the full gate.

use rusqlite::{Connection, OptionalExtension, params};

use crate::Result;

/// The checks `ticket`'s last gate was refused for, one per line, with the commit it ran on;
/// `None` when none are remembered.
pub fn get(conn: &Connection, ticket: &str) -> Result<Option<(String, String)>> {
    Ok(conn
        .query_row(
            "SELECT checks, head FROM land_refusals WHERE ticket = ?1",
            [ticket],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

/// Remembers that `ticket`'s gate on `head` was refused for `checks`, one per line, at `at`
/// milliseconds, in place of any earlier refusal.
pub fn record(conn: &Connection, ticket: &str, checks: &str, head: &str, at: i64) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO land_refusals (ticket, checks, head, at) VALUES (?1, ?2, ?3, ?4)",
        params![ticket, checks, head, at],
    )?;
    Ok(())
}

/// Forgets `ticket`'s refusal, once it lands, is released or is closed.
pub fn forget(conn: &Connection, ticket: &str) -> Result<()> {
    conn.execute("DELETE FROM land_refusals WHERE ticket = ?1", [ticket])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::open_in_memory;

    #[test]
    fn a_ticket_keeps_its_last_refusal_until_forgotten() {
        let conn = open_in_memory().unwrap();
        assert_eq!(get(&conn, "T1").unwrap(), None);
        record(&conn, "T1", "unit:a", "c1", 1).unwrap();
        record(&conn, "T1", "unit:b\nunit:c", "c2", 2).unwrap();
        record(&conn, "T2", "unit:a", "c3", 3).unwrap();
        assert_eq!(
            get(&conn, "T1").unwrap(),
            Some(("unit:b\nunit:c".to_owned(), "c2".to_owned()))
        );
        forget(&conn, "T1").unwrap();
        assert_eq!(get(&conn, "T1").unwrap(), None);
        assert!(get(&conn, "T2").unwrap().is_some());
    }
}
