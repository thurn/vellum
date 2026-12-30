//! Starting a supervised command: the grant, the run directory and the supervisor. A verb that
//! runs in the daemon waits for its command on the same thread ([`SupervisedLauncher::run`]);
//! a verb that runs in a process of its own asks the daemon only to start it
//! ([`SupervisedLauncher::begin`]) and waits for the run's `lock` and `result.json` itself (see
//! `crate::host`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use ignite_core::protocol::Class;
use ignite_core::time::Timestamp;
use ignite_core::traits::{CommandSpec, Launcher, RunResult, Yields};
use ignite_os::jobserver;

use super::grants::{GrantFile, GrantGuard, watch_for_stop};
use super::jobserver::{compiles_only, runs_nextest};
use super::{CORES, Run, Started, SupervisedLauncher, peaks};
use ignite_core::traits::Reserve;

use crate::sched::{Beside, Grant, GrantRequest, RunGrant};

/// A command whose last runs each used less CPU than this, in milliseconds, is quick: it starts
/// at once on one core instead of waiting for a grant. `uv sync`, which builds the Python
/// environment that most check families list their checks with, used at most 1.2 CPU-seconds
/// and 5 s in 82 runs but waited up to 726 s for a core behind the machine's compiles, and every
/// check family listed in a new tree waited with it.
pub(super) const QUICK_CPU_MS: u64 = 2_000;
/// The recorded runs a command needs before it counts as quick.
const QUICK_RUNS: usize = 5;

/// The variables of a grant that a test runner takes its number of threads from when it starts.
const TEST_THREADS: [&str; 2] = ["NEXTEST_TEST_THREADS", "RUST_TEST_THREADS"];

/// The cores set aside for `spec`, and for a landing's lint checks and the listing beside them,
/// which have none set aside, the part they belong to.
fn reserve_of(spec: &CommandSpec) -> (Option<Reserve>, Option<Beside>) {
    let lint = match spec.reserve {
        Some(Reserve::LandingLint) => true,
        Some(Reserve::LandingListing) => false,
        other => return (other, None),
    };
    (None, spec.tree.clone().map(|tree| Beside { tree, lint }))
}

/// What [`SupervisedLauncher::grant`] got for a command.
pub(super) struct Granted {
    pub(super) grant: Grant,
    /// The class it asked in: the command's own, or `batch` for a long test of a justiciar.
    pub(super) class: Class,
    /// For an `ignite run` or a justiciar's test, the record the next daemon needs.
    pub(super) run: Option<RunGrant>,
}

/// How [`SupervisedLauncher::launch`] ended.
pub(super) enum Launch {
    /// The supervisor runs the command under the grant the guard holds.
    Started(Started, GrantGuard),
    /// The caller cancelled while the command waited for its grant.
    Cancelled,
    /// The run directory or the supervisor could not be made.
    Failed(io::Error),
}

impl Launcher for SupervisedLauncher {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.run_with(spec, None, None, None)
    }

    fn try_run(&self, spec: &CommandSpec) -> io::Result<RunResult> {
        self.try_run_with(spec, None, None, None)
    }

    fn run_with_output(&self, spec: &CommandSpec, output: &dyn Fn(&Path)) -> RunResult {
        self.run_with(spec, None, Some(output), None)
    }

    fn run_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        output: &dyn Fn(&Path),
    ) -> RunResult {
        self.run_with(spec, None, Some(output), Some(held))
    }

    fn run_until(&self, spec: &CommandSpec, cancelled: &(dyn Fn() -> bool + Sync)) -> RunResult {
        self.run_with(spec, Some(cancelled), None, None)
    }

    fn run_until_yielding(
        &self,
        spec: &CommandSpec,
        held: &dyn Yields,
        cancelled: &(dyn Fn() -> bool + Sync),
    ) -> RunResult {
        self.run_with(spec, Some(cancelled), None, Some(held))
    }
}

/// Runs each command under a supervisor at once, without asking the scheduler for cores. For a
/// short command that uses almost no CPU and must not wait behind builds on a busy machine, such
/// as a CLI probe turn: one model turn that prints a word.
pub struct Unscheduled(pub Arc<SupervisedLauncher>);

impl Launcher for Unscheduled {
    fn run(&self, spec: &CommandSpec) -> RunResult {
        self.run_now(spec).map_or_else(
            |error| super::not_started(spec, &error),
            |(_, result)| result,
        )
    }

    fn try_run(&self, spec: &CommandSpec) -> io::Result<RunResult> {
        let (run, result) = self.run_now(spec)?;
        // A supervisor takes the run's lock before it starts the command, and leaves the file.
        if !run.dir().join(super::LOCK).exists() {
            let log = fs::read_to_string(run.dir().join(super::SUPERVISOR_LOG)).unwrap_or_default();
            return Err(io::Error::other(match log.trim() {
                "" => "the supervisor exited before it started the command",
                said => said,
            }));
        }
        Ok(result)
    }
}

impl Unscheduled {
    fn run_now(&self, spec: &CommandSpec) -> io::Result<(Run, RunResult)> {
        let started = match self.0.start(spec, Vec::new(), 0.0) {
            Ok(started) => started,
            Err(error) => {
                self.0.prune_now_and_then();
                return Err(error);
            }
        };
        let run = started.run().clone();
        let result = started.wait();
        self.0.finished(&spec.args, &result);
        Ok((run, result))
    }
}

impl SupervisedLauncher {
    /// Waits for the command's grant, queued as if first asked for at `since` (now, when
    /// `None`), and starts its supervisor. A cancelled request is withdrawn. The command waits
    /// for its cores without `held`.
    pub(super) fn launch(
        &self,
        spec: &CommandSpec,
        since: Option<Timestamp>,
        cancelled: &dyn Fn() -> bool,
        held: Option<&dyn Yields>,
    ) -> Launch {
        // A newly leased tree's Cargo target directories are replaced by a copy of another
        // tree's build (see `trees/seed.rs`). Only the daemon's builds waited for the copy, so a
        // check's listing or an `ignite run` command could start Cargo in the tree first. A
        // compile that still held Cargo's lock when the copy was ready threw the copy away (33
        // of 560 seeds in one daemon log), and a command that held no lock, such as a test run,
        // had its target directory swapped while it ran. Every command waits for the copy.
        if crate::trees::wait_until_seeded_or(&spec.cwd, cancelled).is_err() {
            return Launch::Cancelled;
        }
        // The run directory comes before the grant, because a grant that changes keeps its size
        // in a file there from the moment it is granted.
        let dir = match self.new_run() {
            Ok(dir) => dir,
            Err(error) => return Launch::Failed(error),
        };
        // Every command gets a jobserver, whatever its first word, so that the Cargo builds a
        // script, `just` or `uv` starts follow the grant as it grows. Only a Cargo command that
        // only compiles shrinks: what other commands run besides Cargo, such as tests, keeps
        // the thread count it started with. Where there is no jobserver, a command keeps the
        // size it started with, unless it rereads its cores file.
        if self.quick(spec) {
            return self.start_quick(dir, spec);
        }
        let shrinks = shrinks_with(jobserver::AVAILABLE, &spec.args);
        let cores_file = self
            .scheduler
            .as_ref()
            .filter(|_| jobserver::AVAILABLE || shrinks || spec.grows)
            .map(|_| dir.join(CORES));
        let granted =
            self.grant_yielding(spec, shrinks, cores_file.as_ref(), since, cancelled, held);
        // The grant is released when its guard is dropped, however the caller ends.
        let Some((granted, class, run)) = granted else {
            let _ = fs::remove_dir_all(&dir);
            return Launch::Cancelled;
        };
        // A build can take in requests that came while it waited.
        let changed = held.and_then(Yields::arguments).map(|args| CommandSpec {
            args,
            ..spec.clone()
        });
        let spec = changed.as_ref().unwrap_or(spec);
        let held = granted;
        let grant = held.grant();
        // The scheduler reads the CPU the command uses, from the group its supervisor records
        // once it starts, so cores the command leaves idle can go to waiting requests.
        if let Some(scheduler) = &self.scheduler {
            scheduler.watch(grant.id, dir.join(super::GROUP));
        }
        let follows = cores_file.is_some();
        let jobserver = cores_file
            .filter(|_| jobserver::AVAILABLE)
            .zip(self.scheduler.as_ref())
            .map(|(file, scheduler)| (file, scheduler.max_alone()));
        let (reserve, _) = reserve_of(spec);
        let file = GrantFile {
            class,
            cores: grant.cores,
            resources: grant.resources.clone(),
            asked: Some(spec.cores),
            follows,
            shrinks,
            reserve,
            priority_ticket: grant.priority_ticket.clone(),
            urgency: grant.urgency,
            run,
        };
        let mut env = grant.env();
        if let Some(threads) = self.scheduler.as_ref().and_then(|scheduler| {
            scheduler.test_threads(class, reserve, follows.then_some(spec.cores))
        }) {
            for (name, value) in &mut env {
                if TEST_THREADS.contains(&name.as_str()) {
                    *value = threads.max(grant.cores).to_string();
                }
            }
        }
        let queued_s = grant.queued_s as f64;
        match self.start_in(dir, spec, env, queued_s, jobserver, Some(file)) {
            Ok(started) => {
                // The scheduler stops `idle` work when a higher class waits or holds what it
                // needs; stopping ends the command. The thread ends when the grant is released.
                if let (Class::Idle, Some(scheduler)) = (spec.class, &self.scheduler) {
                    let id = held.grant().id;
                    watch_for_stop(scheduler, id, started.run().clone(), self.stop_grace_s);
                }
                Launch::Started(started, held)
            }
            Err(error) => Launch::Failed(error),
        }
    }

    /// Whether `spec`'s command starts without a grant ([`is_quick`]); never without a
    /// scheduler, where every command starts at once anyway.
    fn quick(&self, spec: &CommandSpec) -> bool {
        self.scheduler.is_some() && is_quick(&self.cpu, spec)
    }

    /// Starts a quick command at once on one core, without asking the scheduler. Its
    /// environment says one core (`CARGO_BUILD_JOBS=1` among it), so a quick command that
    /// turns out to compile after all uses one core. No grant is recorded for a restarted
    /// daemon to take over.
    fn start_quick(&self, dir: PathBuf, spec: &CommandSpec) -> Launch {
        let grant = Grant {
            id: 0,
            cores: 1,
            resources: Vec::new(),
            queued_s: 0,
            cores_file: None,
            priority_ticket: None,
            urgency: None,
        };
        let env = grant.env();
        let held = GrantGuard::new(None, grant);
        match self.start_in(dir, spec, env, 0.0, None, None) {
            Ok(started) => Launch::Started(started, held),
            Err(error) => Launch::Failed(error),
        }
    }

    /// Starts `spec`'s command and returns its run directory once its supervisor holds the
    /// run's lock, without waiting for the command. The command waits for its grant first,
    /// queued as if first asked for at `since` and without `held`; `None` when `cancelled`
    /// turned true meanwhile, or when `held` says that the command is not to run.
    ///
    /// The grant stays held until the command has finished: a thread of this daemon waits for
    /// the supervisor and then gives the grant back. If the daemon restarts first, the next one
    /// registers the grant again from the run's `spec.json` (see
    /// [`SupervisedLauncher::adopt_unfinished`]).
    pub fn begin(
        self: &Arc<Self>,
        spec: &CommandSpec,
        since: Timestamp,
        cancelled: &dyn Fn() -> bool,
        held: Option<&dyn Yields>,
    ) -> io::Result<Option<PathBuf>> {
        match self.launch(spec, Some(since), cancelled, held) {
            Launch::Started(started, held) => {
                let dir = started.run().dir().to_path_buf();
                let launcher = Arc::clone(self);
                let args = spec.args.clone();
                thread::spawn(move || {
                    let result = started.wait();
                    drop(held);
                    launcher.finished(&args, &result);
                });
                Ok(Some(dir))
            }
            Launch::Cancelled => Ok(None),
            Launch::Failed(error) => Err(error),
        }
    }

    /// Records what a finished command used, for the scheduler's memory gate, and deletes old
    /// run directories now and then.
    pub(super) fn finished(&self, args: &[String], result: &RunResult) {
        if result.exit.is_some() && !result.hung {
            let key = peaks::key(args);
            self.peaks.record(&key, result.usage.peak_mb);
            // At least 1, since a run that measured nothing is not recorded.
            let cpu_ms = (result.usage.cpu_s * 1000.0).round() as u64;
            self.cpu.record(&key, cpu_ms.max(1));
        }
        self.prune_now_and_then();
    }

    /// Asks the scheduler for the command's cores, and returns with them the record of an
    /// `ignite run`'s or a justiciar's test's grant. A grant with a `cores_file` keeps its size
    /// there and grows as cores free up, which the command's jobserver follows. A Cargo build
    /// that only compiles also shrinks while a higher class waits.
    pub(super) fn grant(
        &self,
        spec: &CommandSpec,
        shrinks: bool,
        cores_file: Option<PathBuf>,
        since: Option<Timestamp>,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<Granted> {
        let Some(scheduler) = &self.scheduler else {
            let grant = Grant {
                id: 0,
                cores: spec.cores.max(1),
                resources: spec.resources.clone(),
                queued_s: 0,
                cores_file: None,
                priority_ticket: None,
                urgency: None,
            };
            return Some(Granted {
                grant,
                class: spec.class,
                run: None,
            });
        };
        let placing = self
            .agent_priority
            .as_ref()
            .map_or_default(|priority| priority.place(spec));
        let (reserve, beside) = reserve_of(spec);
        let request = GrantRequest {
            class: placing.class.unwrap_or(spec.class),
            cores: spec.cores,
            resources: spec.resources.clone(),
            // The median peak of the command's recent runs, so that the scheduler holds a
            // command back while less than that is free.
            memory_mb: self.usual_memory(&spec.args),
            shrinks,
            grows: spec.grows
                || (cores_file.is_some()
                    && spec.class == Class::Tip
                    && runs_nextest(&spec.args)
                    && scheduler
                        .test_threads(spec.class, reserve, Some(spec.cores))
                        .is_some()),
            cores_file,
            reserve,
            priority_ticket: placing.priority_ticket,
            urgency: placing.urgency,
            run: super::run_verb::is_run(spec),
            beside,
        };
        let grant = match since {
            Some(since) => scheduler.acquire_since(&request, since, cancelled),
            None => scheduler.acquire_until(&request, cancelled),
        }?;
        let run = match placing.test_began {
            Some(began) => Some(scheduler.test_grant(grant.id, &request, grant.cores, began)),
            None => scheduler.run_grant(&request, grant.cores),
        };
        Some(Granted {
            grant,
            class: request.class,
            run,
        })
    }
}

impl Run {
    /// A run directory, as `crate::host` names it to a verb process.
    pub fn at(dir: PathBuf) -> Run {
        Run {
            dir,
            recovered: None,
        }
    }
}

/// Whether a command's grant gives cores back while a higher class waits: only a Cargo command
/// that only compiles ([`compiles_only`]), and only under a jobserver (`jobserver`, which is
/// [`jobserver::AVAILABLE`] outside tests). Without one, Cargo keeps the `CARGO_BUILD_JOBS` it
/// started with, so a grant that shrank would free cores its compile jobs still use.
fn shrinks_with(jobserver: bool, args: &[String]) -> bool {
    jobserver && compiles_only(args)
}

/// Whether a command that says it `grows` ([`CommandSpec::grows`]) gets a grant that grows. A
/// command that compiles follows a growing grant only through its jobserver (`jobserver`, which
/// is [`jobserver::AVAILABLE`] outside tests): without one, Cargo keeps the `CARGO_BUILD_JOBS` of
/// the grant's first size. On Windows before it had a jobserver, the `client` product's build
/// was granted one core while cores were short, its grant then grew to ten in the scheduler's
/// count, and Cargo compiled one crate at a time for over an hour while the machine reported
/// no free cores at 25% CPU. Such a command instead keeps the size it was granted.
pub fn grows_with(jobserver: bool, grows: bool, compiles: bool) -> bool {
    grows && (jobserver || !compiles)
}

/// [`grows_with`] on this platform.
pub fn grows_here(grows: bool, compiles: bool) -> bool {
    grows_with(jobserver::AVAILABLE, grows, compiles)
}

/// Whether `spec`'s command is quick ([`QUICK_CPU_MS`]) by the CPU its last runs recorded in
/// `cpu`: each of at least [`QUICK_RUNS`] runs used little CPU, it needs no shared resource,
/// and it is not `idle` work, which must stay stoppable. A command that names Cargo is never
/// quick: a build that found nothing to compile in its last runs can still have everything to
/// compile in its next, and on one core.
///
/// `cargo tree` compiles nothing, so it is quick without any recorded runs, which its arguments
/// seldom have: they name the packages of one build. The last 201 runs on one machine used at
/// most 0.5 CPU-seconds each and waited 85 minutes for cores in all. Three of them held up the
/// end of the first round of release train 37 (December 24, 2026) for 285 seconds.
fn is_quick(cpu: &peaks::Peaks, spec: &CommandSpec) -> bool {
    let reads_graph = spec.args.first().is_some_and(|arg| arg == "cargo")
        && spec.args.get(1).is_some_and(|arg| arg == "tree");
    spec.resources.is_empty()
        && spec.class != Class::Idle
        && (reads_graph
            || !spec.args.iter().any(|arg| arg.contains("cargo"))
                && cpu.all_below(&peaks::key(&spec.args), QUICK_CPU_MS, QUICK_RUNS))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(args: &[&str]) -> CommandSpec {
        CommandSpec {
            args: args.iter().map(|&a| a.to_owned()).collect(),
            cwd: PathBuf::from("."),
            env: Vec::new(),
            class: Class::Agent,
            cores: 12,
            resources: Vec::new(),
            grows: false,
            tree: None,
            ticket: None,
            hang_limit_s: None,
            reserve: None,
        }
    }

    #[test]
    fn a_command_whose_last_runs_were_quick_starts_without_a_grant() {
        let dir = ignite_core::test_files::temp_dir()
            .join(format!("ignite-quick-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let cpu = peaks::Peaks::load(dir.join("cpu.json"));
        let sync = spec(&["uv", "sync", "--quiet"]);
        let key = peaks::key(&sync.args);
        for _ in 0..QUICK_RUNS - 1 {
            cpu.record(&key, 900);
        }
        assert!(!is_quick(&cpu, &sync), "too few runs recorded");
        cpu.record(&key, 1_200);
        assert!(is_quick(&cpu, &sync));

        // Idle work, a shared resource or one slow run keeps the queue.
        assert!(!is_quick(
            &cpu,
            &CommandSpec {
                class: Class::Idle,
                ..sync.clone()
            }
        ));
        let pages = CommandSpec {
            resources: vec!["pages".to_owned()],
            ..sync.clone()
        };
        assert!(!is_quick(&cpu, &pages));
        cpu.record(&key, 40_000);
        assert!(!is_quick(&cpu, &sync));

        // A Cargo build that compiled nothing in its last runs still waits for cores.
        let build = spec(&["cargo", "build", "--quiet"]);
        for _ in 0..QUICK_RUNS {
            cpu.record(&peaks::key(&build.args), 300);
        }
        assert!(!is_quick(&cpu, &build));

        // `cargo tree` never compiles, so it needs no recorded runs.
        let tree = spec(&["cargo", "tree", "-e", "features", "-p", "app"]);
        assert!(is_quick(&cpu, &tree));
        assert!(!is_quick(
            &cpu,
            &CommandSpec {
                class: Class::Idle,
                ..tree
            }
        ));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn without_a_jobserver_a_compiling_command_keeps_the_size_it_was_granted() {
        let build = spec(&["cargo", "build", "--quiet"]).args;
        assert!(shrinks_with(true, &build));
        assert!(!shrinks_with(false, &build));

        // A compiling build that says it grows (the `client` product) grows only under a
        // jobserver; a command that only rereads its cores file grows either way.
        assert!(grows_with(true, true, true));
        assert!(!grows_with(false, true, true));
        assert!(grows_with(false, true, false));
        assert!(!grows_with(true, false, false));
    }
}

#[cfg(test)]
#[path = "begin_tests.rs"]
mod seeding_tests;
