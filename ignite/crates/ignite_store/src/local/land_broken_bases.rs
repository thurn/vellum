//! The base on which a ticket's last landing gate could not build a product. Each `ignite land`
//! runs in a process of its own, so the ticket's next landing reads it here and moves to a newer
//! tip instead of building the same broken inputs again.

use rusqlite::{Connection, OptionalExtension, params};

use crate::Result;

/// The base `ticket`'s last gate could not build on; `None` when none is remembered.
pub fn get(conn: &Connection, ticket: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT base FROM land_broken_bases WHERE ticket = ?1",
            [ticket],
            |row| row.get(0),
        )
        .optional()?)
}

/// Remembers that `ticket`'s gate could not build on `base`, in place of any earlier base.
pub fn record(conn: &Connection, ticket: &str, base: &str) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO land_broken_bases (ticket, base) VALUES (?1, ?2)",
        params![ticket, base],
    )?;
    Ok(())
}

/// Forgets `ticket`'s base, once a gate builds or the ticket lands, is released or is closed.
pub fn forget(conn: &Connection, ticket: &str) -> Result<()> {
    conn.execute("DELETE FROM land_broken_bases WHERE ticket = ?1", [ticket])?;
    Ok(())
}
