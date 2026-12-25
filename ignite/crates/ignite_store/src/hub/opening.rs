//! Opening the hub's database.

use std::path::Path;

use rusqlite::Connection;

use super::{MIGRATIONS, fix_outcomes, write_queue};
use crate::{Result, migrate};

/// The size, in bytes, the hub's write-ahead log is cut back to after a checkpoint. Without a
/// limit the log stays at the largest size it ever reached, 1.3 GB on 2026-12-03.
pub const JOURNAL_SIZE_LIMIT: i64 = 256 * 1024 * 1024;

/// Opens (creating if needed) and migrates the hub's database. Its waits for the write lock
/// queue in this process (see [`write_queue`]).
pub fn open(path: &Path) -> Result<Connection> {
    let mut conn = migrate::open(path, MIGRATIONS)?;
    conn.pragma_update(None, "journal_size_limit", JOURNAL_SIZE_LIMIT)?;
    write_queue::install(&conn)?;
    fix_outcomes::resume_after_rollback(&mut conn)?;
    Ok(conn)
}

/// Tools reading a live hub database must leave its schema and journal settings alone.
pub use crate::migrate::open_read_only;

/// A migrated in-memory hub database, for tests.
pub fn open_in_memory() -> Result<Connection> {
    migrate::open_in_memory(MIGRATIONS)
}
