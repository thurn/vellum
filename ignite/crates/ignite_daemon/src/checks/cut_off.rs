//! Keeping the passes of a check command that died with a cloud session's container.
//!
//! The results of a command are stored when the command ends, because only then is each check
//! known to have passed, failed or flaked. A command can hold a thousand tests, and Claude's
//! cloud restarts containers while commands run: on 2026-12-22 at least nine test runs, checks
//! and landings died that way, and each lost every test its running command had passed. The
//! container keeps its disk across a restart, so the command's output is still there.
//!
//! So a cloud session's runner keeps a journal of each command it starts, a folder in
//! `batches/` beside its result files that holds the input hash of every check asked for
//! ([`JOURNAL`]), the results file of a `jsonl` command and the files its tests recorded as
//! opened. The command's environment names the folder ([`BATCH_ENV`]), which is how its run
//! directory, and so its output, is found again. The folder is deleted once the command's
//! results are stored, and is locked while its runner lives, so an unlocked folder belongs to a
//! runner that died.
//!
//! [`Checks::recover`] reads those folders before a family's checks run. A check whose input
//! hash now is the one it had then, that passed and never failed in the dead runner's commands,
//! and whose results were never marked `unkeyed`, is settled as passed exactly as if its command had just ended. A failure is never taken
//! over: the check runs again, as a first failure does. A command that outlived its runner is
//! ended first, since nobody would read its results and it holds the cores and the build
//! locks that the new run needs.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::{Arc, PoisonError};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use ignite_core::ids::CheckName;
use ignite_core::manifest::{Adapter, Family};
use ignite_core::protocol::Outcome;
use ignite_core::protocol::hub::{ResultCost, ResultKey};
use ignite_core::time::Timestamp;

use super::{CheckRun, Checks, Final, Keyed, Listed, OpenTree, Reported, RunOptions, adapters};
use super::{path_text, run_reads};
use crate::server::Context;
use crate::supervise::{ResultFile, Run, SpecFile};

/// The variable that names a check command's journal folder.
pub(crate) const BATCH_ENV: &str = "IGNITE_BATCH";

/// The folder, among the runner's result files, that holds one folder per journal.
const BATCHES: &str = "batches";

/// The file in a journal's folder that holds the [`Record`].
const JOURNAL: &str = "keys.json";

/// The file in a journal's folder that its runner holds locked while it lives.
const LOCK: &str = "lock";

/// How long the journal of a dead runner is kept.
const KEEP: Duration = Duration::from_hours(24);

/// What a journal says of its command.
#[derive(Serialize, Deserialize)]
struct Record {
    family: String,
    /// When the command was about to start.
    at: Timestamp,
    keys: Vec<ResultKey>,
}

/// The journal of a command whose results are not stored yet.
pub(super) struct Journal {
    family: String,
    dir: PathBuf,
    /// Held, never read: the open file keeps the lock.
    _lock: File,
}

/// One command of a dead runner: its variables, its output and whether it ended well.
struct DeadRun {
    spec: SpecFile,
    output: PathBuf,
    succeeded: bool,
}

impl DeadRun {
    fn variable(&self, name: &str) -> Option<&str> {
        self.spec
            .env
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// The Ignite home's folder of run directories, which is beside its folder of result files.
fn runs_beside(outputs: &Path) -> PathBuf {
    outputs.with_file_name("runs")
}

/// Whether the file or folder `path` is kept in a journal, which is deleted as a whole.
pub(super) fn journaled(path: &Path) -> bool {
    path.parent()
        .and_then(Path::parent)
        .is_some_and(|folder| folder.ends_with(BATCHES))
}

/// Locks the journal in `dir`; `None` while its runner lives.
fn lock(dir: &Path) -> Option<File> {
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join(LOCK))
        .ok()?;
    file.try_lock().ok().map(|()| file)
}

/// The journals in `outputs` whose runners died, each with its lock.
fn dead(outputs: &Path) -> Vec<(PathBuf, Record, File)> {
    let Ok(entries) = fs::read_dir(outputs.join(BATCHES)) else {
        return Vec::new();
    };
    let mut found: Vec<_> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let dir = entry.path();
            let written = fs::metadata(dir.join(JOURNAL)).ok()?.modified().ok()?;
            let held = lock(&dir)?;
            if SystemTime::now()
                .duration_since(written)
                .is_ok_and(|age| age > KEEP)
            {
                let _ = fs::remove_dir_all(&dir);
                return None;
            }
            let record = serde_json::from_slice(&fs::read(dir.join(JOURNAL)).ok()?).ok()?;
            Some((dir, record, held))
        })
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// The run directories under `runs`, by the journal their commands name.
fn runs_by_journal(runs: &Path) -> BTreeMap<String, Vec<(Run, SpecFile)>> {
    let mut found: BTreeMap<String, Vec<(Run, SpecFile)>> = BTreeMap::new();
    let mut dirs: Vec<PathBuf> = fs::read_dir(runs)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect();
    dirs.sort();
    for dir in dirs {
        let spec = fs::read(dir.join("spec.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<SpecFile>(&bytes).ok());
        if let Some(spec) = spec
            && let Some((_, batch)) = spec.env.iter().find(|(key, _)| key == BATCH_ENV)
        {
            let batch = batch.clone();
            found.entry(batch).or_default().push((Run::at(dir), spec));
        }
    }
    found
}

/// What `run` left, once it no longer runs.
fn read_run(run: &Run, spec: SpecFile) -> DeadRun {
    let result = fs::read(run.dir().join("result.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<ResultFile>(&bytes).ok());
    DeadRun {
        spec,
        output: run.output_path(),
        succeeded: result.is_some_and(|result| result.exit == Some(0) && !result.hung),
    }
}

/// Ends `run` if its command outlived the runner that started it.
fn end(run: &Run, spec: &SpecFile) {
    if !run.is_running() {
        return;
    }
    eprintln!(
        "ignite: ending {}, whose runner died before it finished",
        run.dir().display()
    );
    let _ = run.end();
    let _ = run.wait();
    let tree = spec.tree_path.as_deref().unwrap_or(&spec.cwd);
    crate::build::repair::mark_ended(spec, tree);
}

/// The checks that `reports` say passed, and never said anything else about. A test that the
/// restart itself killed is not a word against the test. A check marked `unkeyed` read something
/// its input hash does not cover, so its pass may not hold now and it is left out.
fn passes(reports: &[Reported]) -> BTreeSet<CheckName> {
    let mut passed: BTreeSet<CheckName> = BTreeSet::new();
    let mut doubted: BTreeSet<&CheckName> = BTreeSet::new();
    for report in reports {
        if report.unkeyed {
            doubted.insert(&report.check);
        } else if report.outcome == Outcome::Pass {
            passed.insert(report.check.clone());
        } else if !report.interrupted {
            doubted.insert(&report.check);
        }
    }
    passed.retain(|check| !doubted.contains(check));
    passed
}

/// What a `jsonl` command of a dead runner reported. A command that did not end well may have
/// been in the middle of the check it named last.
fn jsonl_reports(run: &DeadRun) -> Vec<Reported> {
    let text = run
        .variable(adapters::RESULTS_ENV)
        .and_then(|file| fs::read_to_string(file).ok())
        .unwrap_or_default();
    if run.succeeded {
        adapters::jsonl_results(&text)
    } else {
        adapters::jsonl_results_cut_short(&text)
    }
}

/// How many checks had passed in the commands of dead runners that started at or after
/// `since`, whose results were never stored. `outputs` is the runner's folder of result files.
pub(crate) fn passed_since(outputs: &Path, since: Timestamp) -> usize {
    let journals = dead(outputs);
    if journals.is_empty() {
        return 0;
    }
    let mut runs = runs_by_journal(&runs_beside(outputs));
    journals
        .into_iter()
        .filter(|(_, record, _)| record.at >= since)
        .flat_map(|(dir, ..)| runs.remove(&path_text(&dir)).unwrap_or_default())
        .map(|(run, spec)| {
            let run = read_run(&run, spec);
            if run.variable(adapters::RESULTS_ENV).is_some() {
                return passes(&jsonl_reports(&run)).len();
            }
            let text = fs::read_to_string(&run.output).unwrap_or_default();
            text.lines()
                .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
                .filter(|event| event["type"] == "test" && event["event"] == "ok")
                .count()
        })
        .sum()
}

impl Checks {
    /// Starts the journal of a command of `family` that runs `checks`, in a cloud session.
    /// `None` on a fleet machine, whose commands outlive its daemon, and when it cannot be
    /// written: the command runs all the same.
    pub(super) fn journal(&self, ctx: &Context, family: &str, checks: &[Keyed]) -> Option<PathBuf> {
        if !crate::land::publish::is_cloud(ctx) {
            return None;
        }
        let batches = self.settings.outputs.join(BATCHES);
        fs::create_dir_all(&batches).ok()?;
        // A restarted container gives out the same process IDs again, so a name can be taken.
        let dir = loop {
            let count = self.next_file.fetch_add(1, Ordering::Relaxed);
            let dir = batches.join(format!("{}-{count}", std::process::id()));
            match fs::create_dir(&dir) {
                Ok(()) => break dir,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(_) => return None,
            }
        };
        let held = lock(&dir)?;
        let record = Record {
            family: family.to_owned(),
            at: ctx.clock.now(),
            keys: checks.iter().map(|keyed| keyed.key.clone()).collect(),
        };
        fs::write(dir.join(JOURNAL), serde_json::to_vec(&record).ok()?).ok()?;
        self.journals
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Journal {
                family: family.to_owned(),
                dir: dir.clone(),
                _lock: held,
            });
        Some(dir)
    }

    /// Ends the journals of `family`'s commands. With `stored`, their results are in the result
    /// cache and the folders are deleted. Without it, the commands were stopped before every
    /// check had a verdict, as when a container shuts down, and the folders stay for
    /// [`Checks::recover`].
    pub(super) fn close_journals(&self, family: &str, stored: bool) {
        let mut journals = self.journals.lock().unwrap_or_else(PoisonError::into_inner);
        journals.retain(|journal| {
            if journal.family != family {
                return true;
            }
            if stored {
                let _ = fs::remove_dir_all(&journal.dir);
            }
            false
        });
    }

    /// A new file for a `jsonl` command's results, in the command's journal if it has one.
    pub(super) fn results_file(&self, journal: Option<&Path>) -> PathBuf {
        let folder = journal.unwrap_or(&self.settings.outputs);
        let file = folder.join(format!(
            "results-{}-{}.jsonl",
            std::process::id(),
            self.next_file.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::create_dir_all(folder);
        let _ = fs::remove_file(&file);
        file
    }

    /// Settles as passed each check of `pending` that passed on the same inputs in a command
    /// whose runner died, and returns the others. See the module documentation.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn recover(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        name: &str,
        family: &Family,
        pending: Vec<Keyed>,
        options: &RunOptions,
        run: &mut CheckRun,
    ) -> Vec<Keyed> {
        if options.rerun || !crate::land::publish::is_cloud(ctx) {
            return pending;
        }
        let mut journals = dead(&self.settings.outputs);
        journals.retain(|(_, record, _)| record.family == name);
        if journals.is_empty() {
            return pending;
        }
        let mut runs = runs_by_journal(&runs_beside(&self.settings.outputs));
        let mut reports: Vec<Reported> = Vec::new();
        for (dir, record, _held) in &journals {
            let keys: BTreeMap<&CheckName, &ResultKey> =
                record.keys.iter().map(|key| (&key.check, key)).collect();
            let same: Vec<Keyed> = pending
                .iter()
                .filter(|keyed| keys.get(&keyed.key.check) == Some(&&keyed.key))
                .cloned()
                .collect();
            for (dead, spec) in runs.remove(&path_text(dir)).unwrap_or_default() {
                end(&dead, &spec);
                let dead = read_run(&dead, spec);
                let mut reported = match family.adapter {
                    Adapter::Jsonl => jsonl_reports(&dead),
                    Adapter::Nextest => {
                        let listed: Vec<Arc<Listed>> =
                            same.iter().map(|k| k.listed.clone()).collect();
                        let text = fs::read_to_string(&dead.output).unwrap_or_default();
                        adapters::nextest_results(&text, &listed)
                    }
                };
                reported.retain(|report| same.iter().any(|k| k.key.check == report.check));
                if let Some(reads) = dead.variable(run_reads::READS_ENV) {
                    self.note_run_reads(Path::new(reads), name, &same, &reported);
                }
                reports.append(&mut reported);
            }
        }
        let passed = passes(&reports);
        let (recovered, rest): (Vec<Keyed>, Vec<Keyed>) = pending
            .into_iter()
            .partition(|keyed| passed.contains(&keyed.key.check));
        if recovered.is_empty() {
            return rest;
        }
        crate::steps::step(format!(
            "reusing {} passes of {name} from a command that was cut off",
            recovered.len()
        ));
        let finals: Vec<Final> = recovered
            .into_iter()
            .map(|keyed| {
                let cost = ResultCost::default();
                (keyed, Outcome::Pass, None, None, cost, None)
            })
            .collect();
        self.settle(ctx, tree, family, (finals, BTreeMap::new()), options, run);
        rest
    }
}
