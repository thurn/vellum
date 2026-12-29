//! Running a cloud session's fleet run on this machine (see
//! [`ignite_core::protocol::delegation`]).
//!
//! A cloud container ends any command after two hours, so a session's `ignite run` with a longer
//! hang limit is queued at the hub as a fleet run instead (`super::cloud_run`). A machine that
//! offers the capability of `[pool.cloud.runs]` takes one at a time ([`FleetRunner::round`]):
//!
//! 1. It fetches the session's committed `HEAD`, which the session sent to the hub as the
//!    ticket's saved work, and checks it out in a worktree under the current build tree root.
//! 2. It runs the command there under its own `ignite run`, with the session's class and hang
//!    limit, so the command gets cores from the scheduler and is recorded like any other. The
//!    fleet-side CLI waits on any pending handle from the local daemon. The
//!    command is wrapped in `ignite internal relay-progress`, which copies the progress lines the
//!    command writes to `IGNITE_PROGRESS_FILE` into a file this runner reads.
//! 3. Every [`BEAT`] it sends the latest progress line to the hub, which is also how the hub
//!    knows the run is still alive.
//! 4. When the command ends, it sends back what `ignite run` printed, its exit code, and the
//!    files under the run's `keep` paths that the command changed, added or deleted, then removes
//!    the worktree.
//!
//! A daemon that restarts during a run loses step 4, so [`FleetRunner::remove_leftovers`] removes
//! the worktrees of such runs once no process works in them.

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use ignite_core::config::Config;
use ignite_core::protocol::client::Exit;
use ignite_core::protocol::delegation::{
    DelegationAsk, DelegationFile, DelegationJob, DelegationResult, FleetRun, MAX_OUTPUT_BYTES,
    MAX_RESULT_BYTES, MAX_RUN_FILES, RUN_DELEGATE, encode,
};
use ignite_core::traits::Result;
use ignite_os::occupants::Occupants as _;
use ignite_os::proc::{Group, Processes as _};

use crate::trees::Trees;

use super::DelegateHub;

/// Where delegated fleet runs put their worktrees and progress files under the tree root.
pub(crate) const FLEET_RUNS_DIR: &str = ".fleet-runs";

/// How often a running fleet run's progress goes to the hub.
pub const BEAT: Duration = Duration::from_secs(60);

/// How often the fleet runs' loop looks for worktrees that a stopped daemon left behind. A command
/// can outlive the daemon that started it, so one look at the start is not enough.
pub const CLEAN_EVERY: Duration = Duration::from_mins(30);

/// How often `ignite internal relay-progress` copies the command's progress line.
const RELAY_EVERY: Duration = Duration::from_secs(5);

/// How long past its hang limit a fleet run's `ignite run` may take before this runner kills it:
/// `ignite run` ends the command at the limit itself, so this only covers a hung `ignite run`.
const PAST_LIMIT: Duration = Duration::from_mins(15);

/// The hub as the fleet-run loop sees it: the delegated commands' routes, and progress.
pub trait FleetRunHub: DelegateHub {
    /// Sends `line` as the progress of fleet run `id`.
    fn progress(&self, id: &str, line: &str) -> Result<()>;
}

/// Whether the machine `hostname` runs fleet runs: `[pool.cloud.runs]` names a capability it
/// offers.
pub fn serves(config: &Config, hostname: &str) -> bool {
    let capability = config
        .pool
        .cloud
        .as_ref()
        .and_then(|cloud| cloud.runs.as_ref())
        .map(|runs| runs.capability.as_str());
    capability.is_some_and(|capability| config.machine_offers(hostname).contains(capability))
}

/// What the loop needs to run a fleet run.
pub struct FleetRunner {
    /// Supplies the main checkout, remote and current build tree root.
    pub trees: Trees,
    pub machine: String,
    /// The `ignite` executable the run's `ignite run` is.
    pub ignite: PathBuf,
}

impl FleetRunner {
    /// One round of the loop: asks the hub for a fleet run, runs it and sends its result.
    /// Returns whether there was one.
    pub fn round(&self, hub: &dyn FleetRunHub) -> Result<bool> {
        let ask = DelegationAsk {
            names: vec![RUN_DELEGATE.to_owned()],
        };
        let Some(job) = hub.next(&ask)? else {
            return Ok(false);
        };
        eprintln!(
            "ignite: running fleet run {} for {} ({}): {}",
            job.id,
            job.session,
            job.ticket,
            job.args.join(" ")
        );
        let (mut result, contents) = self.run(&job, hub);
        result.machine.clone_from(&self.machine);
        hub.finish(&job.id, &encode(&result, &contents))?;
        Ok(true)
    }

    /// Removes the worktrees of fleet runs whose daemon stopped before the run ended, under any
    /// tree root this repository has used. Call it only between rounds, when no run of this
    /// runner is under way. A worktree that a process still works in stays for a later call.
    pub fn remove_leftovers(&self) -> Result<()> {
        let repo = &self.trees.config().repo;
        for tree in ignite_git::worktree::list(repo)? {
            let path = tree.path;
            let Some(scratch) = path.parent().filter(|dir| dir.ends_with(FLEET_RUNS_DIR)) else {
                continue;
            };
            match ignite_os::Native.occupants(&path) {
                Ok(inside) if inside.is_empty() => {}
                Ok(_) => continue,
                Err(error) => {
                    eprintln!(
                        "ignite: leftover fleet run worktree {} kept, its processes are unknown: \
                         {error}",
                        path.display()
                    );
                    continue;
                }
            }
            if let Err(error) = ignite_git::worktree::remove(repo, &path) {
                eprintln!(
                    "ignite: leftover fleet run worktree {} not removed: {error}",
                    path.display()
                );
                continue;
            }
            if let Some(id) = path.file_name() {
                let relay = scratch.join(format!("{}.progress", id.to_string_lossy()));
                let _ = std::fs::remove_file(relay);
            }
            eprintln!(
                "ignite: removed the worktree {} of a fleet run that a restart interrupted",
                path.display()
            );
        }
        Ok(())
    }

    fn run(&self, job: &DelegationJob, hub: &dyn FleetRunHub) -> (DelegationResult, Vec<Vec<u8>>) {
        let Some(run) = job.run.as_ref().filter(|_| job.name == RUN_DELEGATE) else {
            return (
                DelegationResult::failed("the job is not a fleet run"),
                Vec::new(),
            );
        };
        if let Err(why) = run.check(&job.args) {
            return (DelegationResult::failed(why), Vec::new());
        }
        let config = self.trees.config();
        if let Err(error) =
            ignite_git::refs::fetch_commit(&config.repo, &config.remote, &run.commit)
        {
            return (
                DelegationResult::failed(format!(
                    "the session's commit {} could not be fetched: {error}",
                    run.commit
                )),
                Vec::new(),
            );
        }
        // A fleet settings change can move the next job while this one still uses its checkout.
        let scratch = self.trees.root().join(FLEET_RUNS_DIR);
        if let Err(error) = std::fs::create_dir_all(&scratch) {
            return (
                DelegationResult::failed(format!("cannot create {}: {error}", scratch.display())),
                Vec::new(),
            );
        }
        let tree = scratch.join(&job.id);
        let relay = scratch.join(format!("{}.progress", job.id));
        if let Err(error) = ignite_git::worktree::add_detached(&config.repo, &tree, &run.commit) {
            return (
                DelegationResult::failed(format!("no worktree at {}: {error}", run.commit)),
                Vec::new(),
            );
        }
        let command = command_for(job, run, &self.ignite, &relay);
        let outcome = execute(&command, &tree, run, &mut || {
            let line = crate::supervise::read_progress(&relay)
                .unwrap_or_else(|| "running, no progress reported yet".to_owned());
            if let Err(error) = hub.progress(&job.id, &line) {
                eprintln!("ignite: fleet run {} progress not sent: {error}", job.id);
            }
        });
        let result = match outcome {
            Ok(output) if output.exit == Some(i32::from(Exit::Running.code())) => (
                DelegationResult::failed("the fleet CLI exited before its run finished"),
                Vec::new(),
            ),
            Ok(output) => {
                let (files, contents, deleted, left_out) = kept(&tree, run, output.stdout.len());
                let mut error = match (output.timed_out, output.exit) {
                    (true, _) => Some(format!(
                        "`ignite run` ran past its hang limit by {} minutes and was killed",
                        PAST_LIMIT.as_secs() / 60
                    )),
                    (false, None) => Some("the fleet CLI exited without reporting a status".into()),
                    _ => None,
                };
                if let Some(left_out) = left_out {
                    error = Some(error.map_or(left_out.clone(), |e| format!("{e}; {left_out}")));
                }
                let result = DelegationResult {
                    exit: output.exit,
                    stdout: output.stdout,
                    stderr: output.stderr,
                    error,
                    files,
                    deleted,
                    machine: String::new(),
                };
                (result, contents)
            }
            Err(error) => (DelegationResult::failed(error), Vec::new()),
        };
        if let Err(error) = ignite_git::worktree::remove(&config.repo, &tree) {
            eprintln!("ignite: fleet run {} worktree not removed: {error}", job.id);
        }
        let _ = std::fs::remove_file(&relay);
        result
    }
}

/// The command that submits and follows `job` on this machine, with progress relayed to `relay`.
pub fn command_for(
    job: &DelegationJob,
    run: &FleetRun,
    ignite: &Path,
    relay: &Path,
) -> Vec<String> {
    let ignite = ignite.display().to_string();
    let mut command = vec![
        ignite.clone(),
        "internal".to_owned(),
        "fleet-run".to_owned(),
        "--".to_owned(),
        "--class".to_owned(),
        run.class.clone(),
        "--ticket".to_owned(),
        job.ticket.to_string(),
        "--hang-limit".to_owned(),
        run.hang_limit_s.to_string(),
        "--".to_owned(),
        ignite,
        "internal".to_owned(),
        "relay-progress".to_owned(),
        relay.display().to_string(),
        "--".to_owned(),
    ];
    command.extend(job.args.iter().cloned());
    command
}

/// What the run's `ignite run` printed and how it ended.
struct Output {
    exit: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
}

/// Runs `command` in `tree`, calling `beat` every [`BEAT`] until it ends.
fn execute(
    command: &[String],
    tree: &Path,
    run: &FleetRun,
    beat: &mut dyn FnMut(),
) -> std::result::Result<Output, String> {
    let (first, rest) = command.split_first().ok_or("no command")?;
    let mut process = Command::new(first);
    process
        .args(rest)
        .current_dir(tree)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let native = ignite_os::Native;
    let mut group = native
        .spawn_group(&mut process)
        .map_err(|error| format!("could not start `{first}`: {error}"))?;
    let stdout = read_stream(group.child.stdout.take().map(|s| Box::new(s) as _));
    let stderr = read_stream(group.child.stderr.take().map(|s| Box::new(s) as _));
    let deadline = Instant::now() + Duration::from_secs(run.hang_limit_s) + PAST_LIMIT;
    let (status, timed_out) = wait(&mut group, deadline, beat);
    if !timed_out {
        let _ = native.end_group(&mut group);
    }
    Ok(Output {
        exit: status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
        timed_out,
    })
}

fn wait(group: &mut Group, deadline: Instant, beat: &mut dyn FnMut()) -> (Option<i32>, bool) {
    beat();
    let mut next_beat = Instant::now() + BEAT;
    loop {
        match group.child.try_wait() {
            Ok(Some(status)) => return (status.code(), false),
            Ok(None) if Instant::now() >= deadline => {
                let _ = ignite_os::Native.end_group(group);
                return (group.child.wait().ok().and_then(|s| s.code()), true);
            }
            Ok(None) => {
                if Instant::now() >= next_beat {
                    beat();
                    next_beat = Instant::now() + BEAT;
                }
                thread::sleep(Duration::from_secs(1));
            }
            Err(_) => return (None, false),
        }
    }
}

/// Reads a stream to its end on a thread, keeping its first [`MAX_OUTPUT_BYTES`].
fn read_stream(stream: Option<Box<dyn std::io::Read + Send>>) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut kept = Vec::new();
        if let Some(mut stream) = stream {
            let _ = stream
                .by_ref()
                .take(MAX_OUTPUT_BYTES as u64)
                .read_to_end(&mut kept);
            let _ = std::io::copy(&mut stream, &mut std::io::sink());
        }
        String::from_utf8_lossy(&kept).into_owned()
    })
}

/// The files under `run`'s keep paths in the checkout `tree` that differ from its `HEAD`: those
/// changed or added with their bytes, those deleted, and a note when some did not fit in a
/// result, whose output already takes `used` bytes.
pub fn kept(
    tree: &Path,
    run: &FleetRun,
    used: usize,
) -> (
    Vec<DelegationFile>,
    Vec<Vec<u8>>,
    Vec<String>,
    Option<String>,
) {
    let changes = match ignite_git::changed::uncommitted_under(tree, &run.keep) {
        Ok(changes) => changes,
        Err(error) => {
            let note = format!("the files the command wrote could not be listed: {error}");
            return (Vec::new(), Vec::new(), Vec::new(), Some(note));
        }
    };
    let (mut files, mut contents, mut left_out) = (Vec::new(), Vec::new(), 0usize);
    let mut total = used as u64 + 64 * 1024;
    let deleted: Vec<String> = changes
        .deleted
        .into_iter()
        .filter(|path| run.keeps(path))
        .take(MAX_RUN_FILES)
        .collect();
    for path in changes.paths.into_iter().filter(|path| run.keeps(path)) {
        let file = path.split('/').fold(tree.to_path_buf(), |p, s| p.join(s));
        // A folder git lists as untracked, or a file gone since it was listed.
        let Ok(bytes) = std::fs::read(file) else {
            continue;
        };
        if files.len() + deleted.len() >= MAX_RUN_FILES
            || total + bytes.len() as u64 + path.len() as u64 * 2 > MAX_RESULT_BYTES
        {
            left_out += 1;
            continue;
        }
        total += bytes.len() as u64 + path.len() as u64 * 2;
        files.push(DelegationFile {
            printed: path.clone(),
            path,
            bytes: bytes.len() as u64,
        });
        contents.push(bytes);
    }
    let note = (left_out > 0).then(|| {
        format!(
            "{left_out} changed files under the kept paths did not fit in one result (at most \
             {MAX_RUN_FILES} files and {} MiB), so they were not sent back; keep fewer paths",
            MAX_RESULT_BYTES / (1024 * 1024)
        )
    });
    (files, contents, deleted, note)
}

/// `ignite internal relay-progress <file> -- <command>`: runs `command` with this process's
/// environment, and while it runs copies the last line of the file `IGNITE_PROGRESS_FILE` names
/// into `file`, so a fleet runner that started this process under `ignite run` can read it.
/// Exits with the command's exit code.
pub fn relay(file: &Path, command: &[String]) -> std::result::Result<i32, String> {
    let (first, rest) = command.split_first().ok_or("no command after `--`")?;
    let source = std::env::var_os(crate::supervise::PROGRESS_ENV).map(PathBuf::from);
    let mut child = Command::new(first)
        .args(rest)
        .spawn()
        .map_err(|error| format!("could not start `{first}`: {error}"))?;
    let mut last = None;
    loop {
        if let Some(source) = &source {
            let line = crate::supervise::read_progress(source);
            if line.is_some() && line != last {
                if let Some(line) = &line {
                    let _ = std::fs::write(file, format!("{line}\n"));
                }
                last = line;
            }
        }
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.code().unwrap_or(1)),
            Ok(None) => thread::sleep(RELAY_EVERY),
            Err(error) => return Err(error.to_string()),
        }
    }
}

#[cfg(test)]
#[path = "fleet_run_tests.rs"]
mod tests;
