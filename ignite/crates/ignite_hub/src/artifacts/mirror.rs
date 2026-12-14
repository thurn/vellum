//! The mirror: a copy of each build artifact in storage outside the hub, made by the command
//! `[hub.mirror] command` names (`tools/cloud/r2_put.sh`). The hub does not know what the
//! storage is. A file `.mirrored-<name>` beside an artifact says its mirror command succeeded, so
//! an artifact without one is run again at the next upkeep. The command runs on a background
//! thread, one artifact at a time, because an upload of a large artifact takes minutes.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use ignite_core::config::MirrorConfig;
use ignite_core::protocol::artifacts::artifact_kind;

/// The prefix of the marker file of a mirrored artifact. No artifact name starts with a dot.
pub(super) const MARKER: &str = ".mirrored-";

/// The marker file name of the artifact `name`.
pub(super) fn marker(name: &str) -> String {
    format!("{MARKER}{name}")
}

/// The mirror command and whether a background thread is running it.
#[derive(Clone, Debug)]
pub struct Mirror {
    command: Vec<String>,
    /// The hub's repository checkout, which a relative program path and the working directory
    /// resolve against.
    root: PathBuf,
    /// Re-mirror interval per artifact kind, in hours (`[hub.mirror] refresh_hours`).
    refresh_hours: BTreeMap<String, u32>,
    /// True while the background thread runs; the condition variable wakes [`Mirror::wait`].
    busy: Arc<(Mutex<bool>, Condvar)>,
}

impl PartialEq for Mirror {
    fn eq(&self, other: &Mirror) -> bool {
        (&self.command, &self.root, &self.refresh_hours)
            == (&other.command, &other.root, &other.refresh_hours)
    }
}

impl Eq for Mirror {}

impl Mirror {
    pub fn new(config: &MirrorConfig, root: &Path) -> Mirror {
        Mirror {
            command: config.command.clone(),
            root: root.to_owned(),
            refresh_hours: config.refresh_hours.clone(),
            busy: Arc::default(),
        }
    }

    /// Starts the background thread over the artifacts in `dir` unless one is running. It
    /// mirrors every artifact without a marker, newest first, and tries each at most once, so a
    /// failing command is retried at the next upkeep and not in a loop.
    pub(super) fn start(&self, dir: &Path) {
        {
            let mut busy = self
                .busy
                .0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if *busy {
                return;
            }
            *busy = true;
        }
        let mirror = self.clone();
        let dir = dir.to_owned();
        thread::spawn(move || {
            let mut tried = BTreeSet::new();
            while let Some(name) = mirror.next(&dir, &tried) {
                mirror.run(&dir, &name);
                tried.insert(name);
            }
            *mirror
                .busy
                .0
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = false;
            mirror.busy.1.notify_all();
        });
    }

    /// Blocks until no background thread is running.
    pub fn wait(&self) {
        let mut busy = self
            .busy
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        while *busy {
            busy = self
                .busy
                .1
                .wait(busy)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    /// Whether `name` needs mirroring: it has no marker, or its kind has a `refresh_hours`
    /// threshold and the marker is at least that old.
    fn needs_mirror(&self, dir: &Path, name: &str, kind: &str, now: SystemTime) -> bool {
        let path = dir.join(marker(name));
        let Ok(metadata) = fs::metadata(&path) else {
            return true;
        };
        let Some(&hours) = self.refresh_hours.get(kind).filter(|&&h| h > 0) else {
            return false;
        };
        let max_age = Duration::from_hours(u64::from(hours));
        metadata
            .modified()
            .ok()
            .and_then(|modified| now.duration_since(modified).ok())
            .is_some_and(|age| age >= max_age)
    }

    /// The newest artifact in `dir` with no fresh marker that is not in `tried`.
    fn next(&self, dir: &Path, tried: &BTreeSet<String>) -> Option<String> {
        let now = SystemTime::now();
        let mut pending: Vec<(SystemTime, String)> = fs::read_dir(dir)
            .ok()?
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let kind = artifact_kind(&name)?;
                if tried.contains(&name) || !self.needs_mirror(dir, &name, kind, now) {
                    return None;
                }
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((modified, name))
            })
            .collect();
        pending.sort();
        pending.pop().map(|(_, name)| name)
    }

    /// Runs the command for `name` and writes its marker on success. A failure is logged.
    fn run(&self, dir: &Path, name: &str) {
        let file = dir.join(name);
        let before = fs::metadata(&file).and_then(|m| m.modified()).ok();
        let arguments: Vec<String> = self
            .command
            .iter()
            .map(|argument| {
                argument
                    .replace("{file}", &file.to_string_lossy())
                    .replace("{name}", name)
            })
            .collect();
        let Some((program, rest)) = arguments.split_first() else {
            return;
        };
        let program = if program.contains('/') {
            self.root.join(program)
        } else {
            PathBuf::from(program)
        };
        let status = Command::new(&program)
            .args(rest)
            .current_dir(&self.root)
            .status();
        match status {
            Ok(status) if status.success() => {
                // An artifact replaced while the command ran has a newer copy to mirror.
                let after = fs::metadata(&file).and_then(|m| m.modified()).ok();
                if before.is_some() && before == after {
                    let _ = fs::write(dir.join(marker(name)), b"");
                }
            }
            Ok(status) => eprintln!("ignite hub: mirroring {name} failed: {status}"),
            Err(error) => eprintln!(
                "ignite hub: mirroring {name} could not run {}: {error}",
                program.display()
            ),
        }
    }
}
