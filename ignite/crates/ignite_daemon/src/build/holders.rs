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
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use ignite_core::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::output_locks::Use;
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
    /// The lock names of the output directories and Cargo profiles held.
    directories: Vec<String>,
    /// Those of `directories` that the command holds alone. It only reads the others, so a
    /// command that only reads them too does not wait for it.
    #[serde(default)]
    replaces: Vec<String>,
    /// Whether the whole tree is held alone.
    alone: bool,
    /// Whether this is a build, which writes the directories.
    #[serde(default)]
    builds: bool,
}

impl Record {
    fn hold(&mut self, directories: &[String], how: &Use) {
        let locks = how.locks(directories);
        self.directories = locks.keys().cloned().collect();
        self.replaces = locks
            .into_iter()
            .filter_map(|(name, exclusive)| exclusive.then_some(name))
            .collect();
    }

    fn name(&self) -> String {
        format!("{} {} ({})", self.verb, self.handle, self.what)
    }

    /// Whether this is a check or a build, which ends by itself or at its hang limit. A raw
    /// `ignite run` may be a program that someone keeps open.
    fn ends(&self) -> bool {
        self.verb != "run"
    }
}

/// A record that stands until this is dropped.
pub(crate) struct Holding {
    record: PathBuf,
    lock: PathBuf,
    entry: Record,
    _held: File,
}

impl Holding {
    fn write(&self) -> std::io::Result<()> {
        // A reader sees the old record or the new one, never half of one.
        let new = self.record.with_extension("new");
        fs::write(&new, serde_json::to_vec(&self.entry)?)?;
        fs::rename(new, &self.record)
    }

    /// Records that the command now uses `directories` as `how` says.
    pub(crate) fn update(&mut self, directories: &[String], how: &Use) {
        self.entry.hold(directories, how);
        let _ = self.write();
    }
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

/// Records that the calling thread's command holds `directories` of `tree` for `what`.
/// Returns `None` for work without a session or a handle.
pub(crate) fn record(
    tree: &Path,
    what: &str,
    directories: &[String],
    how: &Use,
    alone: bool,
    tree_id: impl FnOnce() -> Option<String>,
) -> Option<Holding> {
    write_record(tree, what, directories, how, (alone, false), tree_id)
}

/// Records that the calling thread's command builds `product` into `outputs` of `tree`.
pub(super) fn record_build(
    tree: &Path,
    product: &str,
    outputs: &[String],
    how: &Use,
) -> Option<Holding> {
    let what = format!("the build of {product}");
    write_record(tree, &what, outputs, how, (false, true), || None)
}

fn write_record(
    tree: &Path,
    what: &str,
    directories: &[String],
    how: &Use,
    (alone, builds): (bool, bool),
    tree_id: impl FnOnce() -> Option<String>,
) -> Option<Holding> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let activity = steps::current()?;
    let steps::Kind::Verb(verb) = activity.kind() else {
        return None;
    };
    let mut entry = Record {
        handle: activity.handle()?.to_string(),
        session: activity.work().session?.to_string(),
        verb: verb.clone(),
        what: what.to_owned(),
        started_ms: activity.timing().0.millis(),
        tree_id: tree_id(),
        directories: Vec::new(),
        replaces: Vec::new(),
        alone,
        builds,
    };
    entry.hold(directories, how);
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
        entry,
        _held: held,
    };
    holding.write().ok()?;
    Some(holding)
}

/// The commands that use a tree for its outputs.
pub(crate) struct Users {
    /// Their names, such as `land L-1 (rust)`, joined by `and`.
    pub(crate) names: String,
    /// Whether one of them is a check or a build.
    pub(crate) working: bool,
}

/// The commands that use `tree` for its outputs. A cleanup of the tree waits for all of them.
/// `None` when none left a record. The calling thread's own build is left out, because it may
/// be what asks for the cleanup.
pub(crate) fn users(tree: &Path) -> Option<Users> {
    let me = steps::current().and_then(|activity| activity.handle());
    let me = me.map(|handle| handle.to_string());
    let mut users = records(tree);
    users.retain(|record| !(record.builds && Some(&record.handle) == me.as_ref()));
    (!users.is_empty()).then(|| Users {
        names: names(&users).join(" and "),
        working: users.iter().any(Record::ends),
    })
}

fn names(records: &[Record]) -> Vec<String> {
    let mut names: Vec<_> = records.iter().map(Record::name).collect();
    names.sort();
    names.dedup();
    names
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
    builds: bool,
}

/// A landing can wait on another family in its own verb. Include it in the timing
/// record, but never suggest stopping the waiting verb or another session's command.
fn blockers(tree: &Path, directories: Option<&[String]>, how: &Use) -> Vec<Record> {
    let wanted = directories.map(|dirs| how.locks(dirs));
    records(tree)
        .into_iter()
        .filter(|record| {
            record.alone
                || wanted.as_ref().map_or(!record.directories.is_empty(), |w| {
                    let mut held = record.directories.iter();
                    held.any(|d| {
                        w.get(d)
                            .is_some_and(|exclusive| *exclusive || record.replaces.contains(d))
                    })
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
            builds: record.builds,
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
    let builds = blockers.values().any(|b| b.builds);
    let holds = match (blockers.len(), blockers.values().any(|b| b.alone)) {
        (1, _) if builds => "which holds the outputs this command uses",
        (_, _) if builds => "which hold the outputs this command uses",
        (1, false) => "which reads the outputs this build replaces",
        (1, true) => "which holds the outputs this build replaces",
        (_, false) => "which read the outputs this build replaces",
        (_, true) => "which hold the outputs this build replaces",
    };
    let mut text = format!("{}, {holds}", named.join(" and "));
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
    how: Use,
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
        how: Use,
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
        let records = blockers(self.tree, self.directories, &self.how);
        let holders = names(&records);
        if self.shown.as_ref().is_some_and(|(old, _)| *old == holders) {
            return;
        }
        let same_verb = steps::current().and_then(|activity| {
            let session = activity.work().session?;
            let handle = activity.handle()?;
            let mut same: Vec<_> = records
                .iter()
                .filter(|record| {
                    record.session == session.as_str() && record.handle == handle.as_str()
                })
                .map(Record::name)
                .collect();
            same.sort();
            same.dedup();
            (!same.is_empty()).then(|| same.join(" and "))
        });
        let own = own_blockers(records);
        let what = if !own.is_empty()
            && let Some(activity) = steps::current()
        {
            text(&own, (self.files)().as_deref(), activity.now())
        } else if let Some(same_verb) = same_verb {
            format!("{} held by {same_verb}", self.plain)
        } else {
            self.plain.clone()
        };
        let held = if holders.is_empty() {
            self.plain.clone()
        } else {
            holders.join(" and ")
        };
        let detail = format!("{product} waited for {held}");
        if let Some((shown, waiting)) = &mut self.shown {
            waiting.update_with_reason(&what, None, None, Some(detail));
            *shown = holders;
        } else {
            let waiting = steps::waited::waiting_with_detail(&what, false, Some(detail));
            self.shown = Some((holders, waiting));
        }
    }
}
