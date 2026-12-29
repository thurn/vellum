//! Each `ignite land` runs in a process of its own. When a build or family listing
//! fails, the next landing reads the base here and moves to a newer tip before
//! trying again.

use rusqlite::{Connection, OptionalExtension, params};

use crate::Result;

/// The base where a build or listing failed for `ticket`, if remembered.
pub fn get(conn: &Connection, ticket: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT base FROM land_broken_bases WHERE ticket = ?1",
            [ticket],
            |row| row.get(0),
        )
        .optional()?)
}

/// Records the latest base where a build or listing failed for `ticket`.
pub fn record(conn: &Connection, ticket: &str, base: &str) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO land_broken_bases (ticket, base) VALUES (?1, ?2)",
        params![ticket, base],
    )?;
    Ok(())
}

/// Forgets the base once builds and listings succeed or the ticket leaves the tree.
pub fn forget(conn: &Connection, ticket: &str) -> Result<()> {
    conn.execute("DELETE FROM land_broken_bases WHERE ticket = ?1", [ticket])?;
    Ok(())
}
