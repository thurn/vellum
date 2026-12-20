//! Results of slow dashboard reads, kept for a while so that the pages which show them render
//! quickly.
//!
//! Some parts of a page rerun the dispatcher, or scan a week of history, to answer a question
//! such as which machines are idle. That takes up to a second against a large hub database, and
//! the home page is rendered again every time a ticket changes. A result kept here is reused by
//! every page rendered while it is fresh. Once it is older than that, but not yet too old, the
//! page still shows it while a thread of its own reads it again on a connection of its own, so
//! no page waits for the slow read except the first after the hub starts or after a long quiet
//! spell. Optional warnings use `background` to skip that first wait too.
//!
//! Results are kept per database file and per name. A database in memory, as in tests, keeps
//! nothing, so each render reads it afresh.

use std::any::Any;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{LazyLock, Mutex, PoisonError};

use rusqlite::Connection;

use ignite_core::time::Timestamp;

/// How long a kept result is shown.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lifetime {
    /// Until this age, in seconds, the result is shown as it is.
    pub fresh_s: f64,
    /// Until this age, the result is shown while it is read again in the background. After it,
    /// the page waits for a new read.
    pub stale_s: f64,
}

type Key = (String, &'static str);

struct Entry {
    at: Timestamp,
    value: Box<dyn Any + Send>,
    /// Whether a background read of this entry is running.
    refreshing: bool,
}

static KEPT: LazyLock<Mutex<HashMap<Key, Entry>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// What a lookup found.
enum Found<T> {
    Fresh(T),
    Stale(T),
    Missing,
}

/// The result `name` that `read` returns for `conn`'s database at `now`, kept as `lifetime`
/// says. A failed read is not kept.
pub(crate) fn kept<T, E>(
    conn: &Connection,
    name: &'static str,
    now: Timestamp,
    lifetime: Lifetime,
    read: fn(&Connection, Timestamp) -> Result<T, E>,
) -> Result<T, E>
where
    T: Clone + Send + 'static,
    E: 'static,
{
    let Some(path) = conn.path().filter(|path| !path.is_empty()) else {
        return read(conn, now);
    };
    let key = (path.to_owned(), name);
    match lookup::<T>(&key, now, lifetime) {
        Found::Fresh(value) => Ok(value),
        Found::Stale(value) => {
            refresh_in_background(key, now, read);
            Ok(value)
        }
        Found::Missing => {
            let value = read(conn, now)?;
            store(key, now, value.clone());
            Ok(value)
        }
    }
}

/// For an optional warning, even the first page should not wait for a read. Reserve
/// the missing entry under the same lock so simultaneous visitors start only one read.
pub(crate) fn background<T, E>(
    conn: &Connection,
    name: &'static str,
    now: Timestamp,
    lifetime: Lifetime,
    read: fn(&Connection, Timestamp) -> Result<T, E>,
) -> Result<T, E>
where
    T: Clone + Default + Send + 'static,
    E: 'static,
{
    let Some(path) = conn.path().filter(|path| !path.is_empty()) else {
        return read(conn, now);
    };
    let key = (path.to_owned(), name);
    let value = {
        let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
        let entry = kept.entry(key.clone()).or_insert_with(|| Entry {
            at: now,
            value: Box::new(()),
            refreshing: false,
        });
        let age = now.seconds_since(entry.at);
        let current = entry
            .value
            .downcast_ref::<T>()
            .filter(|_| (0.0..lifetime.stale_s).contains(&age));
        let value = current.cloned().unwrap_or_default();
        if entry.refreshing || (current.is_some() && age < lifetime.fresh_s) {
            return Ok(value);
        }
        entry.refreshing = true;
        value
    };
    refresh_in_background(key, now, read);
    Ok(value)
}

fn lookup<T: Clone + 'static>(key: &Key, now: Timestamp, lifetime: Lifetime) -> Found<T> {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(entry) = kept.get_mut(key) else {
        return Found::Missing;
    };
    let age = now.seconds_since(entry.at);
    // A result from the future, as after the clock went back, is read again.
    if age < 0.0 {
        return Found::Missing;
    }
    let Some(value) = entry.value.downcast_ref::<T>().cloned() else {
        return Found::Missing;
    };
    if age < lifetime.fresh_s {
        Found::Fresh(value)
    } else if age < lifetime.stale_s {
        if entry.refreshing {
            return Found::Fresh(value);
        }
        entry.refreshing = true;
        Found::Stale(value)
    } else {
        Found::Missing
    }
}

fn store<T: Send + 'static>(key: Key, at: Timestamp, value: T) {
    KEPT.lock().unwrap_or_else(PoisonError::into_inner).insert(
        key,
        Entry {
            at,
            value: Box::new(value),
            refreshing: false,
        },
    );
}

fn refresh_in_background<T, E>(
    key: Key,
    now: Timestamp,
    read: fn(&Connection, Timestamp) -> Result<T, E>,
) where
    T: Send + 'static,
    E: 'static,
{
    std::thread::spawn(move || {
        let value = ignite_store::hub::open_read_only(Path::new(&key.0))
            .ok()
            .and_then(|conn| read(&conn, now).ok());
        match value {
            Some(value) => store(key, now, value),
            // The stale result stays; the next page after this one tries again.
            None => {
                if let Some(entry) = KEPT
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .get_mut(&key)
                {
                    entry.refreshing = false;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIFETIME: Lifetime = Lifetime {
        fresh_s: 10.0,
        stale_s: 60.0,
    };

    fn database(name: &str) -> Connection {
        let dir =
            ignite_core::test_files::temp_dir().join(format!("memo-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        ignite_store::hub::open(&dir.join("hub.db")).unwrap()
    }

    /// The seconds since the start of the test, which is what the read reports.
    #[allow(clippy::unnecessary_wraps)] // `kept` takes a read that can fail.
    fn read(_: &Connection, now: Timestamp) -> Result<i64, ()> {
        Ok(now.millis() / 1000)
    }

    #[test]
    fn a_fresh_result_is_reused_and_a_too_old_one_is_read_again() {
        let conn = database("fresh");
        let at = |s: f64| Timestamp::from_millis(0).plus_seconds(s);
        assert_eq!(kept(&conn, "test", at(0.0), LIFETIME, read), Ok(0));
        assert_eq!(kept(&conn, "test", at(9.0), LIFETIME, read), Ok(0));
        assert_eq!(kept(&conn, "test", at(60.0), LIFETIME, read), Ok(60));
        // A clock that went back does not reuse a result from its future.
        assert_eq!(kept(&conn, "test", at(1.0), LIFETIME, read), Ok(1));
    }

    #[test]
    fn a_stale_result_is_shown_while_it_is_read_again() {
        let conn = database("stale");
        let at = |s: f64| Timestamp::from_millis(0).plus_seconds(s);
        assert_eq!(kept(&conn, "test", at(0.0), LIFETIME, read), Ok(0));
        assert_eq!(kept(&conn, "test", at(30.0), LIFETIME, read), Ok(0));
    }

    #[test]
    fn optional_warnings_do_not_block_a_cold_page() {
        let conn = database("warning");
        let now = Timestamp::from_millis(90_000);
        // A synchronous read would return 90. The first page has no warning yet.
        assert_eq!(background(&conn, "warning", now, LIFETIME, read), Ok(0));
    }

    #[test]
    fn a_database_in_memory_keeps_nothing() {
        let conn = Connection::open_in_memory().unwrap();
        let at = |s: f64| Timestamp::from_millis(0).plus_seconds(s);
        assert_eq!(kept(&conn, "test", at(0.0), LIFETIME, read), Ok(0));
        assert_eq!(kept(&conn, "test", at(1.0), LIFETIME, read), Ok(1));
    }
}
