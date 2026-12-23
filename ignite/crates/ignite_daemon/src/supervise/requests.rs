//! Finding runs by the host protocol's request IDs.
//!
//! A command started for a verb process (see `crate::host`) has the [`RequestId`] of the
//! `host-run` call that started it in its environment, as [`REQUEST_VARIABLE`], and so in its
//! run's `spec.json`. A call repeated after the daemon restarted finds the run by that ID
//! instead of starting the command again, and `ignite stop` finds every run of a handle by the
//! ID's handle.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use ignite_core::ids::Handle;
use ignite_core::protocol::host::{REQUEST_VARIABLE, RequestId};

use super::{COLLECTED, GROUP, Run, SPEC, SpecFile, SupervisedLauncher};

impl Run {
    /// The group is written after the supervisor takes the shared tree lock.
    pub(crate) fn holds_tree_lock(&self) -> bool {
        self.dir.join(GROUP).is_file() && self.is_running()
    }
}

/// The request ID a run's spec names, if a verb process's `host-run` started it.
pub fn request_of(spec: &SpecFile) -> Option<&str> {
    spec.env
        .iter()
        .find(|(name, _)| name == REQUEST_VARIABLE)
        .map(|(_, value)| value.as_str())
}

/// Whether the run in `dir` ran the command `args` names in `cwd`, at `commit` when both the
/// run and the caller know the checkout's commit. A request ID names a call only within one verb
/// process: a verb run again in a new process under the same handle counts its calls from 1
/// again, so an ID it sends can name a different command of the dead process. On 2026-12-06 a
/// landing run again after its process died asked to list one family with the ID the first
/// process had used for another family's checks, was handed that run, read its empty output as
/// a failed listing and stopped with "its list failed" pointing at a log of 0 bytes.
pub fn runs_command(dir: &Path, args: &[String], cwd: &Path, commit: Option<&str>) -> bool {
    let Some(spec) = fs::read(dir.join(SPEC))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<SpecFile>(&bytes).ok())
    else {
        return false;
    };
    let recorded = spec
        .env
        .iter()
        .find(|(name, _)| name == crate::adopt::TREE_COMMIT_VARIABLE)
        .map(|(_, value)| value.as_str());
    spec.args == args
        && spec.cwd == cwd
        && (recorded.is_none() || commit.is_none() || recorded == commit)
}

/// How old the runs folder's modification time must be, when the folder is listed, for that
/// listing to be trusted until the time changes. A folder added just after a listing can leave
/// the same modification time on a file system that records it coarsely.
const SETTLED: Duration = Duration::from_secs(2);

/// The request ID each run directory names, kept in memory. A machine keeps thousands of
/// finished runs, and a running verb asks for its own about once a second. A run's `spec.json`
/// never changes once written, so each is read once, and the folder is listed again only when
/// its modification time says a run was added or deleted.
#[derive(Debug, Default)]
pub(super) struct RunIndex(Mutex<Indexed>);

#[derive(Debug, Default)]
struct Indexed {
    /// The runs folder's modification time before the last listing, if it was already
    /// [`SETTLED`] then.
    settled: Option<SystemTime>,
    /// By directory name, the request ID of each run whose spec was read; `None` for a run that
    /// no `host-run` call started.
    read: HashMap<OsString, Option<String>>,
    /// Directories whose `spec.json` could not be read yet, tried again on every call.
    unread: Vec<OsString>,
    /// How many specs have been read, for tests.
    #[cfg(test)]
    specs_read: usize,
}

impl Indexed {
    fn refresh(&mut self, runs: &Path, now: SystemTime) {
        // Read before the listing, so a run added during it changes the time seen next.
        let modified = fs::metadata(runs).and_then(|meta| meta.modified()).ok();
        if modified.is_none() || modified != self.settled {
            self.list(runs);
            self.settled = modified.filter(|modified| {
                now.duration_since(*modified)
                    .is_ok_and(|age| age >= SETTLED)
            });
        }
        for name in std::mem::take(&mut self.unread) {
            let spec = fs::read(runs.join(&name).join(SPEC))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<SpecFile>(&bytes).ok());
            let Some(spec) = spec else {
                self.unread.push(name);
                continue;
            };
            #[cfg(test)]
            {
                self.specs_read += 1;
            }
            self.read.insert(name, request_of(&spec).map(str::to_owned));
        }
    }

    /// Lists the folder, keeping what is known of the runs still in it.
    fn list(&mut self, runs: &Path) {
        let mut known = std::mem::take(&mut self.read);
        self.unread.clear();
        let Ok(entries) = fs::read_dir(runs) else {
            return;
        };
        for name in entries
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
        {
            match known.remove(&name) {
                Some(request) => {
                    self.read.insert(name, request);
                }
                None => self.unread.push(name),
            }
        }
    }
}

impl RunIndex {
    /// The runs under `runs` whose request ID `wanted` accepts, with that ID.
    fn matching(
        &self,
        runs: &Path,
        now: SystemTime,
        wanted: impl Fn(&str) -> bool,
    ) -> Vec<(String, PathBuf)> {
        let mut indexed = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        indexed.refresh(runs, now);
        indexed
            .read
            .iter()
            .filter_map(|(name, request)| Some((name, request.as_ref()?)))
            .filter(|(_, request)| wanted(request))
            .map(|(name, request)| (request.clone(), runs.join(name)))
            .collect()
    }

    fn unfinished_of(&self, runs: &Path, handle: &Handle, now: SystemTime) -> Vec<Run> {
        let mut found: Vec<Run> = self
            .matching(runs, now, |request| RequestId::of_handle(request, handle))
            .into_iter()
            .map(|(_, dir)| dir)
            // A run being deleted can lose its marker before its folder, so its spec must
            // still be there too.
            .filter(|dir| !dir.join(COLLECTED).exists() && dir.join(SPEC).is_file())
            .map(|dir| Run { dir })
            .collect();
        found.sort_by(|a, b| a.dir.cmp(&b.dir));
        found
    }
}

/// Every run directory under `runs` that a `host-run` call started, finished or not, with the
/// request ID it names. Reads every `spec.json`; a launcher keeps an index instead.
pub fn requests_in(runs: &Path) -> Vec<(String, PathBuf)> {
    RunIndex::default().matching(runs, SystemTime::now(), |_| true)
}

impl SupervisedLauncher {
    /// The folder that holds the run directories.
    pub fn runs_folder(&self) -> &Path {
        &self.runs
    }

    /// Every run a `host-run` call started, with its request ID (see [`requests_in`]).
    pub fn requests(&self) -> Vec<(String, PathBuf)> {
        self.index.matching(&self.runs, SystemTime::now(), |_| true)
    }

    /// The runs of `handle`'s verb process whose results nobody has collected: those still
    /// running, and those that finished since the daemon last looked.
    pub fn unfinished_of(&self, handle: &Handle) -> Vec<Run> {
        self.index
            .unfinished_of(&self.runs, handle, SystemTime::now())
    }
}

/// [`SupervisedLauncher::unfinished_of`] for the run directories under `runs`, without an index.
pub fn unfinished_of_in(runs: &Path, handle: &Handle) -> Vec<Run> {
    RunIndex::default().unfinished_of(runs, handle, SystemTime::now())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(env: Vec<(String, String)>) -> SpecFile {
        SpecFile {
            args: vec!["true".to_owned()],
            tree_path: None,
            cwd: PathBuf::from("/trees/tree-01"),
            env,
            queued_s: 0.0,
            jobserver: None,
            build_jobs: None,
            hang_limit_s: None,
            grant: None,
        }
    }

    #[test]
    fn runs_are_found_by_request_and_by_handle_until_collected() {
        let runs = ignite_core::test_files::temp_dir()
            .join(format!("ignite-requests-{}", std::process::id()));
        let _ = fs::remove_dir_all(&runs);
        let write = |name: &str, env: Vec<(String, String)>| {
            let dir = runs.join(name);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join(SPEC), serde_json::to_vec(&spec(env)).unwrap()).unwrap();
            dir
        };
        let variable = |value: &str| vec![(REQUEST_VARIABLE.to_owned(), value.to_owned())];
        let first = write("1", variable("L-6#1"));
        let second = write("2", variable("L-6#2"));
        write("3", variable("L-60#1"));
        write("4", Vec::new());
        let mut found = requests_in(&runs);
        found.sort();
        let ids: Vec<&str> = found.iter().map(|(id, _)| id.as_str()).collect();
        assert_eq!(ids, ["L-6#1", "L-6#2", "L-60#1"]);

        let handle = Handle::new("L-6").unwrap();
        let open: Vec<PathBuf> = unfinished_of_in(&runs, &handle)
            .into_iter()
            .map(|run| run.dir)
            .collect();
        assert_eq!(open, [first.clone(), second]);
        fs::write(first.join(COLLECTED), "").unwrap();
        assert_eq!(unfinished_of_in(&runs, &handle).len(), 1);
        let _ = fs::remove_dir_all(&runs);
    }

    #[test]
    fn an_index_reads_each_spec_once_and_follows_added_collected_and_deleted_runs() {
        let runs = ignite_core::test_files::temp_dir()
            .join(format!("ignite-run-index-{}", std::process::id()));
        let _ = fs::remove_dir_all(&runs);
        let variable = |value: &str| vec![(REQUEST_VARIABLE.to_owned(), value.to_owned())];
        let write_spec = |dir: &Path, request: &str| {
            let bytes = serde_json::to_vec(&spec(variable(request))).unwrap();
            fs::write(dir.join(SPEC), bytes).unwrap();
        };
        let write = |name: &str, request: &str| {
            let dir = runs.join(name);
            fs::create_dir_all(&dir).unwrap();
            write_spec(&dir, request);
            dir
        };
        for old in 0..200 {
            let dir = write(&format!("old-{old}"), &format!("L-7#{old}"));
            fs::write(dir.join(COLLECTED), "").unwrap();
        }
        let first = write("run-1", "L-6#1");

        let handle = Handle::new("L-6").unwrap();
        let index = RunIndex::default();
        let specs_read = || index.0.lock().unwrap().specs_read;
        let settled = || index.0.lock().unwrap().settled.is_some();
        let modified = || fs::metadata(&runs).unwrap().modified().unwrap();
        let open_at = |now: SystemTime| -> Vec<PathBuf> {
            index
                .unfinished_of(&runs, &handle, now)
                .into_iter()
                .map(|run| run.dir)
                .collect()
        };
        let open = || open_at(modified() + SETTLED);

        // A listing made just after a change is not trusted, and one made later is.
        assert_eq!(open_at(modified()), [first.as_path()]);
        assert!(!settled());
        assert_eq!(specs_read(), 201);
        assert_eq!(open(), [first.as_path()]);
        assert!(settled());
        assert_eq!(open(), [first.as_path()]);
        assert_eq!(specs_read(), 201);

        // Added: only the new spec is read, once it has been written.
        let second = runs.join("run-2");
        fs::create_dir(&second).unwrap();
        assert_eq!(open(), [first.as_path()]);
        write_spec(&second, "L-6#2");
        assert_eq!(open(), [first.clone(), second.clone()]);
        assert_eq!(specs_read(), 202);

        // Collected, then deleted.
        fs::write(first.join(COLLECTED), "").unwrap();
        assert_eq!(open(), [second.as_path()]);
        fs::remove_dir_all(&second).unwrap();
        assert!(open().is_empty());
        assert_eq!(index.0.lock().unwrap().read.len(), 201);
        assert_eq!(specs_read(), 202);
        let _ = fs::remove_dir_all(&runs);
    }
}
