//! What libraries say through the `log` crate (wgpu and iroh among them), warnings and errors
//! only. Each goes to `wgpu.log` in the app's data folder with its UTC time, because a phone
//! shows no standard error, and to the journal with source `library`, which puts it in bug
//! reports. Keys, IP addresses and invites are masked first ([`mask`]).

pub(crate) mod mask;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use vellum_session::journal;

/// The span over which repeats of one message are counted.
const WINDOW: Duration = Duration::from_secs(60);
/// The most records of one message the journal gets in one [`WINDOW`].
const PER_WINDOW: u32 = 5;
/// The most messages counted at once, so that messages that all differ cannot grow the map.
const COUNTED: usize = 256;

/// How many times a relay has warned that it is rate-limiting this app.
static RATE_LIMITS: AtomicU64 = AtomicU64::new(0);

/// How many rate-limit warnings the relays have sent so far. A join that sees this rise was
/// throttled. A relay warns at most once for each connection.
pub(crate) fn rate_limits() -> u64 {
    RATE_LIMITS.load(Ordering::Relaxed)
}

thread_local! {
    /// Whether this thread is inside [`LibraryLog`], so that something logged while a message
    /// is formatted or written is dropped rather than recursing.
    static LOGGING: Cell<bool> = const { Cell::new(false) };
}

/// The logger [`super::log_errors_in`] installs. `wgpu.log` gets every line; the journal gets
/// each message as [`Repeats`] allows.
pub(super) struct LibraryLog {
    file: PathBuf,
    repeats: Mutex<Repeats>,
}

impl LibraryLog {
    pub(super) fn new(file: PathBuf) -> LibraryLog {
        LibraryLog {
            file,
            repeats: Mutex::new(Repeats::default()),
        }
    }

    fn write(&self, record: &log::Record) {
        let message = mask::mask(&record.args().to_string());
        let target = record.target();
        // The text is the one `iroh_relay`'s `Status::RateLimited` displays.
        if target.starts_with("iroh") && message.contains("relay is rate-limiting this endpoint") {
            RATE_LIMITS.fetch_add(1, Ordering::Relaxed);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file)
        {
            let _ = writeln!(
                file,
                "{} {} {target}: {message}",
                journal::utc(SystemTime::now()),
                record.level(),
            );
        }
        // The lock is let go before the journal is written, so no thread holds both.
        let entries = self
            .repeats
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .admit(Instant::now(), record.level(), target, message);
        for entry in entries {
            entry.journal();
        }
    }
}

impl log::Log for LibraryLog {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) || LOGGING.replace(true) {
            return;
        }
        super::shielded((), || self.write(record));
        LOGGING.set(false);
    }

    fn flush(&self) {}
}

/// One record for the journal.
#[derive(Debug, PartialEq)]
struct Entry {
    level: log::Level,
    target: String,
    message: String,
    /// How many repeats this record stands for, if it is the count of those left out.
    left_out: Option<u32>,
}

impl Entry {
    fn journal(self) {
        let level = if self.level == log::Level::Error {
            journal::Level::Error
        } else {
            journal::Level::Warn
        };
        let mut data = serde_json::json!({ "target": self.target });
        if let Some(left_out) = self.left_out {
            data["leftOut"] = left_out.into();
        }
        journal::record(level, "library", self.message, data);
    }
}

/// What makes two log calls the same message.
type Key = (log::Level, String, String);

/// How often one message came in its current window.
struct Count {
    since: Instant,
    seen: u32,
}

/// Limits the journal to [`PER_WINDOW`] records of one message a [`WINDOW`]. A window's count
/// of left out repeats is written by the first library message after the window ends, whichever
/// message that is.
#[derive(Default)]
struct Repeats(BTreeMap<Key, Count>);

impl Repeats {
    /// The records to journal for one log call at `now`: the counts of the windows that have
    /// ended, then the message itself unless its window is full.
    fn admit(
        &mut self,
        now: Instant,
        level: log::Level,
        target: &str,
        message: String,
    ) -> Vec<Entry> {
        let mut entries = Vec::new();
        self.0.retain(|key, count| {
            let open = now.duration_since(count.since) < WINDOW;
            if !open {
                entries.extend(left_out(key, count.seen));
            }
            open
        });
        let key = (level, target.to_owned(), message);
        if !self.0.contains_key(&key) && self.0.len() >= COUNTED {
            let oldest = self.0.iter().min_by_key(|(_, count)| count.since);
            if let Some(oldest) = oldest.map(|(key, _)| key.clone())
                && let Some(count) = self.0.remove(&oldest)
            {
                entries.extend(left_out(&oldest, count.seen));
            }
        }
        let count = self.0.entry(key.clone()).or_insert(Count {
            since: now,
            seen: 0,
        });
        count.seen = count.seen.saturating_add(1);
        if count.seen <= PER_WINDOW {
            let (level, target, message) = key;
            entries.push(Entry {
                level,
                target,
                message,
                left_out: None,
            });
        }
        entries
    }
}

/// The record that counts the repeats of `key` left out of a window that saw it `seen` times.
fn left_out((level, target, message): &Key, seen: u32) -> Option<Entry> {
    (seen > PER_WINDOW).then(|| Entry {
        level: *level,
        target: target.clone(),
        message: message.clone(),
        left_out: Some(seen - PER_WINDOW),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warn(repeats: &mut Repeats, at: Instant, message: &str) -> Vec<(String, Option<u32>)> {
        repeats
            .admit(at, log::Level::Warn, "relay", message.to_owned())
            .into_iter()
            .map(|entry| (entry.message, entry.left_out))
            .collect()
    }

    #[test]
    fn the_relays_rate_limit_warning_is_counted() {
        let folder = tempfile::tempdir().expect("a folder");
        let library = LibraryLog::new(folder.path().join("wgpu.log"));
        let before = rate_limits();
        for (target, message) in [
            (
                "iroh::socket",
                "The relay is rate-limiting this endpoint; outbound",
            ),
            ("iroh::socket", "Relay server reports problem"),
        ] {
            log::Log::log(
                &library,
                &log::Record::builder()
                    .level(log::Level::Warn)
                    .target(target)
                    .args(format_args!("{message}"))
                    .build(),
            );
        }
        assert_eq!(rate_limits() - before, 1);
    }

    #[test]
    fn a_repeated_message_is_written_five_times_a_minute_then_counted() {
        let mut repeats = Repeats::default();
        let start = Instant::now();
        let same = ("same endpoint id".to_owned(), None);
        for _ in 0..PER_WINDOW {
            assert_eq!(
                warn(&mut repeats, start, "same endpoint id"),
                std::slice::from_ref(&same)
            );
        }
        for _ in 0..3 {
            assert_eq!(warn(&mut repeats, start, "same endpoint id"), []);
        }
        // Another message has its own count.
        assert_eq!(warn(&mut repeats, start, "slow down").len(), 1);
        assert_eq!(
            warn(&mut repeats, start + WINDOW, "same endpoint id"),
            [("same endpoint id".to_owned(), Some(3)), same]
        );
    }

    #[test]
    fn messages_that_all_differ_are_not_all_counted() {
        let mut repeats = Repeats::default();
        let start = Instant::now();
        for n in 0..COUNTED * 2 {
            assert_eq!(warn(&mut repeats, start, &n.to_string()).len(), 1);
        }
        assert_eq!(repeats.0.len(), COUNTED);
    }
}
