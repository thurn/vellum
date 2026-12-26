//! Who holds a tree's outputs, so that a command waiting for them can name a command of its own
//! session that is in the way.
//!
//! The locks of `output_locks` say only that somebody holds a directory. Commands run in
//! processes of their own, so each holder also writes a record beside the tree, and holds a lock
//! on a second file while the record stands: a record whose lock is free was left by a process
//! that died, and is removed. A worker once waited nine minutes for its own test, whose results
//! were for files it had since edited, and had to search `ignite status` to find it.
//!
//! The records only word a wait. Nothing is stopped or reordered because of them, and a record
//! that cannot be written or read leaves the wait with its ordinary text.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use ignite_core::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::output_locks::{Use, suffixes};
use crate::steps;

/// How the text of a wait for the session's own command starts. `steps::waited` reads it as the
/// same cause as a wait for anybody else's.
pub(crate) const OWN: &str = "your own ";

/// How often a wait looks again at who holds the outputs.
const LOOK_AGAIN: Duration = Duration::from_secs(5);

#[derive(Serialize, Deserialize)]
struct Record {
    handle: String,
    session: String,
    verb: String,
    /// The family of checks, or the program of a raw run.
    what: String,
    started_ms: i64,
    /// The tree's files when the command listed its checks. A raw run lists none.
    tree_id: Option<String>,
    /// The lock names of the output directories held.
    directories: Vec<String>,
    /// Those of `directories` that the command may replace. It only reads the others, so a
    /// command that only reads them too does not wait for it.
    #[serde(default)]
    replaces: Vec<String>,
    /// Whether the whole tree is held alone.
    alone: bool,
}

/// A record that stands until this is dropped.
pub(crate) struct Holding {
    record: PathBuf,
    lock: PathBuf,
    _held: File,
}

impl Drop for Holding {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.record);
        let _ = fs::remove_file(&self.lock);
    }
}

fn prefix(tree: &Path) -> Option<String> {
    Some(format!(".{}.products.holder-", tree.file_name()?.to_str()?))
}

/// Records that the calling thread's command holds `directories` of `tree` for `what`, and may
/// replace those of them in `replaces`. `None` for work no session could name: without a session or a handle.
pub(crate) fn record(
    tree: &Path,
    what: &str,
    directories: &[String],
    replaces: &[String],
    alone: bool,
    tree_id: impl FnOnce() -> Option<String>,
) -> Option<Holding> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let activity = steps::current()?;
    let steps::Kind::Verb(verb) = activity.kind() else {
        return None;
    };
    let entry = Record {
        handle: activity.handle()?.to_string(),
        session: activity.work().session?.to_string(),
        verb: verb.clone(),
        what: what.to_owned(),
        started_ms: activity.timing().0.millis(),
        tree_id: tree_id(),
        directories: suffixes(directories).into_iter().collect(),
        replaces: suffixes(replaces).into_iter().collect(),
        alone,
    };
    let name = format!(
        "{}{}-{}",
        prefix(tree)?,
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let lock = tree.with_file_name(format!("{name}.lock"));
    let record = tree.with_file_name(format!("{name}.json"));
    let held = File::create(&lock).ok()?;
    held.lock().ok()?;
    let holding = Holding {
        record,
        lock,
        _held: held,
    };
    let mut file = File::create(&holding.record).ok()?;
    file.write_all(&serde_json::to_vec(&entry).ok()?).ok()?;
    Some(holding)
}

/// The live records of `tree`, removing those whose process has gone.
fn records(tree: &Path) -> Vec<Record> {
    let Some((prefix, parent)) = prefix(tree).zip(tree.parent()) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if !name.starts_with(&prefix) || Path::new(name).extension() != Some("json".as_ref()) {
            continue;
        }
        let path = entry.path();
        let lock = path.with_extension("lock");
        match File::open(&lock).map(|file| file.try_lock()) {
            Ok(Ok(())) => {
                let _ = fs::remove_file(&path);
                let _ = fs::remove_file(&lock);
            }
            Ok(Err(_)) => {
                let read = fs::read(&path).ok();
                found.extend(read.and_then(|bytes| serde_json::from_slice(&bytes).ok()));
            }
            Err(_) => {}
        }
    }
    found
}

/// One command of the session that is in the way.
struct Blocker {
    verb: String,
    what: Vec<String>,
    started_ms: i64,
    tree_id: Option<String>,
    alone: bool,
}

/// A landing can wait on another family in its own verb. Include it in the timing
/// record, but never suggest stopping the waiting verb or another session's command.
fn blockers(tree: &Path, directories: Option<&[String]>, how: Use<'_>) -> Vec<Record> {
    let wanted = directories.map(suffixes);
    let only_read = how.only_read();
    // Two commands that both only read a directory do not wait for each other.
    let conflicts = |record: &Record, directory: &String| {
        let reads = only_read.as_ref().is_none_or(|r| r.contains(directory));
        !reads || record.replaces.contains(directory)
    };
    records(tree)
        .into_iter()
        .filter(|record| {
            record.alone
                || wanted.as_ref().is_none_or(|w| {
                    let mut held = record.directories.iter();
                    held.any(|d| w.contains(d) && conflicts(record, d))
                })
        })
        .collect()
}

fn own_blockers(records: Vec<Record>) -> BTreeMap<String, Blocker> {
    let mut blockers = BTreeMap::new();
    let Some(activity) = steps::current() else {
        return blockers;
    };
    let Some(session) = activity.work().session else {
        return blockers;
    };
    let me = activity.handle().map(|handle| handle.to_string());
    for record in records {
        if record.session != session.as_str() || Some(&record.handle) == me.as_ref() {
            continue;
        }
        let blocker = blockers.entry(record.handle).or_insert_with(|| Blocker {
            verb: record.verb,
            what: Vec::new(),
            started_ms: record.started_ms,
            tree_id: record.tree_id,
            alone: record.alone,
        });
        if !blocker.what.contains(&record.what) {
            blocker.what.push(record.what);
        }
    }
    blockers
}

/// The text of a wait behind `blockers`, when the tree's files are now `files`.
fn text(blockers: &BTreeMap<String, Blocker>, files: Option<&str>, now: Timestamp) -> String {
    let named: Vec<String> = blockers
        .iter()
        .map(|(handle, blocker)| {
            let age = now.seconds_since(Timestamp::from_millis(blocker.started_ms));
            format!(
                "{OWN}{} {handle} ({}, {})",
                blocker.verb,
                blocker.what.join(" "),
                crate::loop_health::span(age)
            )
        })
        .collect();
    let holds = match (blockers.len(), blockers.values().any(|b| b.alone)) {
        (1, false) => "which reads",
        (1, true) => "which holds",
        (_, false) => "which read",
        (_, true) => "which hold",
    };
    let mut text = format!(
        "{}, {holds} the outputs this build replaces",
        named.join(" and ")
    );
    for (handle, blocker) in blockers {
        let old = blocker.tree_id.as_deref();
        if old.zip(files).is_some_and(|(old, now)| old != now) {
            let whose = if blockers.len() == 1 {
                "its results".to_owned()
            } else {
                format!("the results of {handle}")
            };
            let _ = write!(
                text,
                "; {whose} are for the old files: `ignite stop {handle}`"
            );
        }
    }
    text
}

/// The wait of a command that polls for outputs, worded again when who is in the way changes.
pub(crate) struct OutputsWait<'a> {
    tree: &'a Path,
    directories: Option<&'a [String]>,
    how: Use<'a>,
    /// The text when none of the session's own commands is in the way.
    plain: String,
    files: &'a dyn Fn() -> Option<String>,
    shown: Option<(Vec<String>, steps::Waiting)>,
    looked: Option<Instant>,
}

impl<'a> OutputsWait<'a> {
    pub(crate) fn new(
        tree: &'a Path,
        directories: Option<&'a [String]>,
        how: Use<'a>,
        plain: String,
        files: &'a dyn Fn() -> Option<String>,
    ) -> Self {
        Self {
            tree,
            directories,
            how,
            plain,
            files,
            shown: None,
            looked: None,
        }
    }

    /// Call on each try that finds the outputs still held.
    pub(crate) fn still_waiting(&mut self, product: &str) {
        if self.looked.is_some_and(|at| at.elapsed() < LOOK_AGAIN) {
            return;
        }
        self.looked = Some(Instant::now());
        let records = blockers(self.tree, self.directories, self.how);
        let mut names: Vec<_> = records
            .iter()
            .map(|r| format!("{} {} ({})", r.verb, r.handle, r.what))
            .collect();
        names.sort();
        names.dedup();
        if self.shown.as_ref().is_some_and(|(old, _)| *old == names) {
            return;
        }
        let own = own_blockers(records);
        let what = if !own.is_empty()
            && let Some(activity) = steps::current()
        {
            text(&own, (self.files)().as_deref(), activity.now())
        } else {
            self.plain.clone()
        };
        let held = if names.is_empty() {
            self.plain.clone()
        } else {
            names.join(" and ")
        };
        let detail = format!("{product} waited for {held}");
        // The old wait ends first, so that the new one is the innermost.
        self.shown = None;
        let waiting = steps::waited::waiting_with_detail(&what, false, Some(detail));
        self.shown = Some((names, waiting));
    }
}
