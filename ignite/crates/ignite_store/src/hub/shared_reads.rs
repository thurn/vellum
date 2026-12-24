//! Results read from the tickets and edges, shared by every request until one of those changes.
//!
//! Several requests a second need every live ticket with its edges, or the files that landed
//! tickets touched, and each used to read them from the database again. SQLite could not help:
//! a connection drops its page cache, and its memory map if it has one, as soon as another
//! connection commits anything, and the hub commits several times a second. On December 24, 2026
//! those reads were a third of the CPU that the hub's process used.
//!
//! `meta.tickets_version` is a number that triggers on `tickets` and `edges` raise with every
//! row they add, change or remove, whichever statement does it. The number is part of the
//! database, so a transaction reads the one that belongs to the rows it sees: a result kept for
//! that number is what the transaction would read itself. A request after a write sees a new
//! number and reads again, so a dispatch decision sees every earlier claim, close or dependency.
//!
//! A transaction that has written may see rows that are never committed, so its reads are not
//! kept. A database in memory, as in most tests, has no path to tell it from another, and keeps
//! nothing.

use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionState};

use crate::Result;

/// One result: the version it was read at, and the value.
type Kept = Option<(i64, Arc<dyn Any + Send + Sync>)>;

/// The results by database file and name. Each has a lock of its own, held while the result is
/// read, so requests that arrive together read it once.
type Slots = HashMap<(String, &'static str), Arc<Mutex<Kept>>>;

static SLOTS: LazyLock<Mutex<Slots>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Creates the version and the triggers that raise it. A trigger is not an additive statement
/// for the migration check, but an older build runs with these unchanged: they only write a
/// `meta` row it never reads. The first number is random, so that a database file that replaces
/// another at the same path does not repeat its numbers.
pub(super) fn create_triggers(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "INSERT OR REPLACE INTO meta(key, value)
         VALUES ('tickets_version', (random() & 0xFFFFFFFFFFFF) * 1024);",
    )?;
    for table in ["tickets", "edges"] {
        for change in ["INSERT", "UPDATE", "DELETE"] {
            tx.execute_batch(&format!(
                "CREATE TRIGGER {table}_version_{} AFTER {change} ON {table}
                 BEGIN
                   UPDATE meta SET value = CAST(value AS INTEGER) + 1
                   WHERE key = 'tickets_version';
                 END;",
                change.to_ascii_lowercase()
            ))?;
        }
    }
    Ok(())
}

fn version(conn: &Connection) -> Result<Option<i64>> {
    Ok(conn
        .prepare_cached("SELECT CAST(value AS INTEGER) FROM meta WHERE key = 'tickets_version'")?
        .query_row([], |row| row.get(0))
        .optional()?)
}

/// The result `name` of `read`, which must depend on nothing but the rows of `tickets` and
/// `edges`: not on the time, another table or an argument. `read` must not ask for the same
/// `name` again.
pub fn kept<T: Send + Sync + 'static>(
    conn: &Connection,
    name: &'static str,
    read: impl FnOnce(&Connection) -> Result<T>,
) -> Result<Arc<T>> {
    let Some(path) = conn.path().filter(|path| !path.is_empty()) else {
        return Ok(Arc::new(read(conn)?));
    };
    // The version and the rows must come from one snapshot of the database.
    let _snapshot = conn
        .is_autocommit()
        .then(|| conn.unchecked_transaction())
        .transpose()?;
    let Some(version) = version(conn)? else {
        // A database that a newer build has not migrated yet, opened for reading only.
        return Ok(Arc::new(read(conn)?));
    };
    let slot = Arc::clone(
        SLOTS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry((path.to_owned(), name))
            .or_default(),
    );
    let mut kept = slot.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((at, value)) = kept.as_ref()
        && *at == version
        && let Ok(value) = Arc::clone(value).downcast::<T>()
    {
        return Ok(value);
    }
    let value = Arc::new(read(conn)?);
    // A reader in an older snapshot does not replace what the newer ones share.
    if conn.transaction_state(None::<&str>)? != TransactionState::Write
        && kept.as_ref().is_none_or(|(at, _)| *at < version)
    {
        *kept = Some((version, Arc::clone(&value) as Arc<dyn Any + Send + Sync>));
    }
    Ok(value)
}

#[cfg(test)]
#[path = "shared_reads_tests.rs"]
mod tests;
