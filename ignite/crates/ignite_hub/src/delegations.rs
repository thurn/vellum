//! The delegated commands in flight (see [`ignite_core::protocol::delegation`]): what cloud
//! sessions asked fleet machines to run, which machine runs each, and the results not yet read.
//!
//! They are kept in memory, shared by every listener of one hub database in this process
//! ([`Delegations::for_database`]), because the cloud listener takes requests and the private
//! listener hands them to fleet machines. A request lives for minutes, so a hub that restarts
//! loses only the commands in flight, and their sessions see an unknown id and ask again.
//!
//! Limits keep a session from filling the hub's memory or a fleet machine's queue: each session
//! may have [`MAX_PENDING_PER_SESSION`] commands not yet read, the hub holds [`MAX_JOBS`] in all,
//! and the results held at once take at most [`MAX_STORED_BYTES`].
//!
//! A fleet run (a request with a [`FleetRun`]) runs for hours, so it has its own times: it may
//! wait [`RUN_QUEUED_FOR_S`] for a machine, runs as long as its machine reports progress at least
//! every [`RUN_SILENT_FOR_S`], and its result is kept [`RUN_KEPT_FOR_S`], because the session
//! reads it in waits of under two hours each and may be between two of them.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use ignite_core::config::Delegate;
use ignite_core::config::delegate::{MAX_DELEGATE_ARG_BYTES, MAX_DELEGATE_ARGS, is_name};
use ignite_core::ids::{CloudSessionId, TicketId};
use ignite_core::protocol::delegation::{
    DelegationJob, DelegationPending, DelegationRequest, DelegationResult, DelegationState,
    FleetRun, MAX_PROGRESS_BYTES, MAX_RESULT_BYTES, RUN_DELEGATE, encode,
};
use ignite_core::time::Timestamp;

/// The most commands one session may have that it has not read the result of.
pub const MAX_PENDING_PER_SESSION: usize = 2;

/// The most commands the hub holds, in every state.
pub const MAX_JOBS: usize = 64;

/// The most bytes of results the hub holds at once.
pub const MAX_STORED_BYTES: u64 = 4 * MAX_RESULT_BYTES;

/// How long a command waits for a machine to take it before it fails. Machines that run
/// delegates ask every few seconds, so a command still waiting after this has none to run it.
pub const QUEUED_FOR_S: f64 = 90.0;

/// How long a machine may run a command before the hub stops waiting for its result.
pub const RUNNING_FOR_S: f64 = 300.0;

/// How long a result is kept for its session to read.
pub const KEPT_FOR_S: f64 = 600.0;

/// How long a fleet run waits for a machine to take it. Every machine that runs them may be busy
/// with another, so this is longer than [`QUEUED_FOR_S`].
pub const RUN_QUEUED_FOR_S: f64 = 600.0;

/// How long a machine running a fleet run may go without reporting progress before the hub
/// fails the run. The machine reports every minute whether or not the command printed progress.
pub const RUN_SILENT_FOR_S: f64 = 600.0;

/// How long a fleet run's result is kept for its session to read.
pub const RUN_KEPT_FOR_S: f64 = 4.0 * 3600.0;

/// How long a machine counts as serving a delegate after it last asked for one. A machine that
/// runs a command asks again only when the command ends, so this is longer than
/// [`RUNNING_FOR_S`].
pub const SERVED_FOR_S: f64 = RUNNING_FOR_S + 30.0;

/// How long the hub must have been in contact with machines before it concludes that none
/// serves a delegate. A hub that just started has heard no machine ask yet, and they ask every
/// few seconds.
pub const LISTEN_FOR_S: f64 = 15.0;

/// The commands of every hub database open in this process, by the database's path.
static BY_DATABASE: LazyLock<Mutex<HashMap<PathBuf, Arc<Delegations>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// The commands in flight for one hub.
#[derive(Default)]
pub struct Delegations {
    state: Mutex<State>,
    /// Signalled when a result arrives, so a session's read waiting for it returns.
    finished: Condvar,
}

#[derive(Default)]
struct State {
    jobs: BTreeMap<String, Job>,
    next: u64,
    /// When a machine last asked for each delegate, by the delegate's name.
    served: BTreeMap<String, Timestamp>,
    /// When the hub first handled a delegated command or a machine's ask.
    listening_since: Option<Timestamp>,
}

/// A fleet machine's daemon, as the hub's last heartbeat from it reported.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Daemon {
    pub name: String,
    /// The Ignite commit it runs.
    pub version: String,
}

struct Job {
    name: String,
    args: Vec<String>,
    ticket: TicketId,
    session: CloudSessionId,
    since: Timestamp,
    stage: Stage,
    /// Set for a fleet run.
    run: Option<FleetRun>,
    /// The last progress line its machine sent. A delegate's says that the command stopped.
    progress: Option<String>,
}

impl Job {
    /// Ends it with a result that says why it has none of its own.
    fn fail(&mut self, error: String, now: Timestamp) {
        self.stage = Stage::Done {
            body: encode(&DelegationResult::failed(error), &[]),
        };
        self.since = now;
    }

    /// How long it may wait for a machine, go without word from its machine, and keep its result.
    fn limits(&self) -> (f64, f64, f64) {
        if self.run.is_some() {
            (RUN_QUEUED_FOR_S, RUN_SILENT_FOR_S, RUN_KEPT_FOR_S)
        } else {
            (QUEUED_FOR_S, RUNNING_FOR_S, KEPT_FOR_S)
        }
    }
}

enum Stage {
    Queued,
    Running {
        machine: String,
        /// How long it was queued before this machine took it.
        queued_s: f64,
    },
    Done {
        body: Vec<u8>,
    },
}

/// Why the hub would not take a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The request is malformed (400).
    Invalid(String),
    /// The session or the hub has too many commands in flight (429).
    Busy(String),
    /// No running daemon serves the delegate (409).
    Unserved(String),
}

/// Why the hub would not take a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotTaken {
    /// No command has this id, or another machine runs it (404).
    Unknown,
    /// The hub holds too many bytes of results now (507).
    Full,
}

/// What a session's read finds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read {
    /// No command of the session's has this id, or its result was read already.
    Unknown,
    Pending(DelegationPending),
    /// The result as the machine sent it ([`encode`]).
    Done(Vec<u8>),
}

impl Delegations {
    /// The commands of the hub whose database is `database`, shared by its listeners.
    pub fn for_database(database: &Path) -> Arc<Delegations> {
        lock(&BY_DATABASE)
            .entry(database.to_path_buf())
            .or_default()
            .clone()
    }

    /// Records that a machine asked for the delegates `names`. The machines ask every few
    /// seconds, so this is what the hub knows of which delegates are served.
    ///
    /// An ask says nothing about the delegates it leaves out: one daemon asks for its
    /// delegates and its fleet runs from separate loops, under one machine's token.
    pub fn note_ask(&self, names: &[String], now: Timestamp) {
        let mut state = lock(&self.state);
        state.listening_since.get_or_insert(now);
        for name in names {
            state.served.insert(name.clone(), now);
        }
    }

    /// A machine's ask for a command of the delegates `names`: records what it serves and
    /// gives it the oldest queued one. `machine` is the machine's ID (stored on the running
    /// command so its progress and result match the token that took it); `hostname` is its
    /// registered name, which a delegate's `machine` pin names. A delegate pinned to another
    /// machine is left out of `names` first, so a daemon whose configuration predates the pin
    /// neither counts as serving it nor takes it.
    pub fn ask(
        &self,
        names: &[String],
        delegates: Option<&BTreeMap<String, Delegate>>,
        machine: &str,
        hostname: Option<&str>,
        now: Timestamp,
    ) -> Option<DelegationJob> {
        let names: Vec<String> = names
            .iter()
            .filter(|name| {
                delegates
                    .and_then(|delegates| delegates.get(*name))
                    .is_none_or(|delegate| match hostname {
                        Some(hostname) => delegate.runs_on(hostname),
                        None => delegate.machine.is_none(),
                    })
            })
            .cloned()
            .collect();
        self.note_ask(&names, now);
        self.take(&names, machine, now)
    }

    /// Queues `request` from `session`, which works `ticket`, and returns its id. `daemons` are
    /// the machines whose daemons the hub has heard from lately, and `delegates` the ones the
    /// hub's `ignite.toml` declares: when no machine serves the delegate, the request is
    /// refused at once and the refusal says what the hub knows of why.
    pub fn submit(
        &self,
        ticket: &TicketId,
        session: &CloudSessionId,
        request: &DelegationRequest,
        daemons: &[Daemon],
        delegates: Option<&BTreeMap<String, Delegate>>,
        now: Timestamp,
    ) -> Result<String, Refused> {
        if !is_name(&request.name) {
            return Err(Refused::Invalid(format!(
                "`{}` is not a delegate's name",
                request.name
            )));
        }
        match &request.run {
            Some(run) if request.name == RUN_DELEGATE => {
                run.check(&request.args).map_err(Refused::Invalid)?;
            }
            Some(_) => {
                return Err(Refused::Invalid(format!(
                    "a fleet run's delegate name is `{RUN_DELEGATE}`"
                )));
            }
            None if request.name == RUN_DELEGATE => {
                return Err(Refused::Invalid(format!(
                    "`{RUN_DELEGATE}` is the name of fleet runs, which need a `run`"
                )));
            }
            None => {}
        }
        if request.run.is_none()
            && (request.args.len() > MAX_DELEGATE_ARGS
                || request
                    .args
                    .iter()
                    .any(|a| a.len() > MAX_DELEGATE_ARG_BYTES))
        {
            return Err(Refused::Invalid(format!(
                "give at most {MAX_DELEGATE_ARGS} arguments of at most \
                 {MAX_DELEGATE_ARG_BYTES} bytes each"
            )));
        }
        let mut state = lock(&self.state);
        state.expire(now);
        let listening_since = *state.listening_since.get_or_insert(now);
        if now.seconds_since(listening_since) >= LISTEN_FOR_S && !state.serves(&request.name, now) {
            return Err(Refused::Unserved(unserved(
                &request.name,
                delegates,
                daemons,
            )));
        }
        let pending = state
            .jobs
            .values()
            .filter(|j| &j.session == session)
            .count();
        if pending >= MAX_PENDING_PER_SESSION {
            return Err(Refused::Busy(format!(
                "this session already has {pending} delegated commands whose results it has \
                 not read; read them first"
            )));
        }
        if state.jobs.len() >= MAX_JOBS {
            return Err(Refused::Busy(
                "the hub holds too many delegated commands now; try again in a minute".to_owned(),
            ));
        }
        state.next += 1;
        let id = format!("d{}-{}", now.millis(), state.next);
        state.jobs.insert(
            id.clone(),
            Job {
                name: request.name.clone(),
                args: request.args.clone(),
                ticket: ticket.clone(),
                session: session.clone(),
                since: now,
                stage: Stage::Queued,
                run: request.run.clone(),
                progress: None,
            },
        );
        Ok(id)
    }

    /// The oldest queued command of a delegate in `names`, now marked as run by `machine`.
    pub fn take(&self, names: &[String], machine: &str, now: Timestamp) -> Option<DelegationJob> {
        let mut state = lock(&self.state);
        state.expire(now);
        // Each machine has one synchronous fleet runner. It asks again only after sending
        // its result or losing it (for example on a daemon restart). The separate loop for
        // ordinary delegates can ask at any time and says nothing about a fleet run.
        if names.iter().any(|name| name == RUN_DELEGATE) {
            for job in state.jobs.values_mut() {
                if job.run.is_some()
                    && matches!(&job.stage, Stage::Running { machine: owner, .. } if owner == machine)
                {
                    // An ask received before the latest report cannot supersede it.
                    if now <= job.since {
                        return None;
                    }
                    let why = format!(
                        "{machine} asked for another fleet run without returning this run's result. \
                         Its daemon may have restarted."
                    );
                    job.fail(why, now);
                    self.finished.notify_all();
                }
            }
        } else if state.stop_abandoned(machine, now) {
            self.finished.notify_all();
        }
        let (id, job) = state
            .jobs
            .iter_mut()
            .filter(|(_, job)| matches!(job.stage, Stage::Queued))
            .filter(|(_, job)| names.contains(&job.name))
            .min_by_key(|(_, job)| job.since)?;
        job.stage = Stage::Running {
            machine: machine.to_owned(),
            queued_s: now.seconds_since(job.since),
        };
        job.since = now;
        Some(DelegationJob {
            id: id.clone(),
            name: job.name.clone(),
            args: job.args.clone(),
            ticket: job.ticket.clone(),
            session: job.session.clone(),
            run: job.run.clone(),
        })
    }

    /// Records `line` as the progress of the command `id` that `machine` runs. A fleet run's
    /// also tells the hub the machine is still running it. A delegate's does not restart its
    /// [`RUNNING_FOR_S`]: it only says how far the command got if no result follows.
    pub fn progress(
        &self,
        id: &str,
        machine: &str,
        line: &str,
        now: Timestamp,
    ) -> Result<(), NotTaken> {
        let mut state = lock(&self.state);
        state.expire(now);
        let job = state.jobs.get_mut(id).ok_or(NotTaken::Unknown)?;
        if !matches!(&job.stage, Stage::Running { machine: m, .. } if m == machine) {
            return Err(NotTaken::Unknown);
        }
        let line = line.lines().next().unwrap_or_default().trim();
        if !line.is_empty() {
            let mut end = line.len().min(MAX_PROGRESS_BYTES);
            while !line.is_char_boundary(end) {
                end -= 1;
            }
            job.progress = Some(line[..end].to_owned());
        }
        if job.run.is_some() {
            job.since = now;
        }
        self.finished.notify_all();
        Ok(())
    }

    /// Keeps `body`, the result of command `id` that `machine` runs, for its session to read.
    pub fn finish(
        &self,
        id: &str,
        machine: &str,
        body: Vec<u8>,
        now: Timestamp,
    ) -> Result<(), NotTaken> {
        let mut state = lock(&self.state);
        state.expire(now);
        let stored = state.stored_bytes();
        let job = state.jobs.get_mut(id).ok_or(NotTaken::Unknown)?;
        if !matches!(&job.stage, Stage::Running { machine: m, .. } if m == machine) {
            return Err(NotTaken::Unknown);
        }
        if stored + body.len() as u64 > MAX_STORED_BYTES {
            let failed = DelegationResult {
                machine: machine.to_owned(),
                ..DelegationResult::failed(
                    "the hub holds too many results now; run the command again in a minute",
                )
            };
            job.stage = Stage::Done {
                body: encode(&failed, &[]),
            };
            job.since = now;
            self.finished.notify_all();
            return Err(NotTaken::Full);
        }
        job.stage = Stage::Done { body };
        job.since = now;
        self.finished.notify_all();
        Ok(())
    }

    /// The result of `session`'s command `id`, waiting up to `wait` for it. A result is given
    /// once and then forgotten.
    pub fn read(&self, id: &str, session: &CloudSessionId, wait: Duration, now: Timestamp) -> Read {
        let deadline = Instant::now() + wait;
        let mut state = lock(&self.state);
        loop {
            state.expire(now);
            let Some(job) = state.jobs.get(id).filter(|job| &job.session == session) else {
                return Read::Unknown;
            };
            let pending = match &job.stage {
                Stage::Done { .. } => break,
                Stage::Queued => DelegationPending {
                    state: DelegationState::Queued,
                    machine: None,
                    progress: None,
                    last_report_ms: None,
                },
                Stage::Running { machine, .. } => DelegationPending {
                    state: DelegationState::Running,
                    machine: Some(machine.clone()),
                    progress: job.progress.clone(),
                    last_report_ms: job.run.as_ref().map(|_| job.since.millis()),
                },
            };
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Read::Pending(pending);
            }
            state = self
                .finished
                .wait_timeout(state, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        match state.jobs.remove(id).map(|job| job.stage) {
            Some(Stage::Done { body }) => Read::Done(body),
            _ => Read::Unknown,
        }
    }
}

/// What a session is told when no machine has asked for delegate `name` lately.
fn unserved(
    name: &str,
    delegates: Option<&BTreeMap<String, Delegate>>,
    daemons: &[Daemon],
) -> String {
    let mut running: Vec<String> = Vec::new();
    for daemon in daemons {
        let version = if daemon.version.is_empty() {
            "an unknown version"
        } else {
            &daemon.version
        };
        let entry = format!("{version} ({})", daemon.name);
        if !running.contains(&entry) {
            running.push(entry);
        }
    }
    let running = if running.is_empty() {
        "no daemon has reported to the hub lately".to_owned()
    } else {
        format!("the daemons run {}", running.join(", "))
    };
    let delegate = delegates.and_then(|delegates| delegates.get(name));
    let why = if delegate.is_some() || name == RUN_DELEGATE {
        let pin = delegate
            .and_then(|delegate| delegate.machine.as_ref())
            .map_or_else(String::new, |machine| format!(", pinned to `{machine}`"));
        format!(
            "no fleet machine has asked for `{name}` commands in the last {SERVED_FOR_S} \
             seconds. The hub's ignite.toml declares the delegate{pin}, and {running}. The \
             machine that runs it may be offline or restarting, or its daemon's loop for these \
             commands may be stopped. Run the command again in a few minutes. If it is still \
             refused"
        )
    } else {
        format!(
            "`{name}` is not a delegate in the hub's ignite.toml, and {running}. A delegate \
             added on a branch runs only once the release branch has it and the hub and \
             daemons have updated. Until then"
        )
    };
    format!(
        "{why}, keep the ticket and work on the parts that do not need the delegate, or \
         release it without adding `needs:fleet`, quoting this refusal."
    )
}

impl State {
    /// Whether a machine asked for `name` recently enough to still be serving it. A machine busy
    /// with a command asks again when it ends, at most [`RUNNING_FOR_S`] later, which
    /// [`SERVED_FOR_S`] covers.
    ///
    /// A machine running a fleet run asks again only when the run ends, hours later, so a machine
    /// that runs a command of `name` now also serves it.
    fn serves(&self, name: &str, now: Timestamp) -> bool {
        self.served
            .get(name)
            .is_some_and(|at| now.seconds_since(*at) < SERVED_FOR_S)
            || self
                .jobs
                .values()
                .any(|job| job.name == name && matches!(job.stage, Stage::Running { .. }))
    }

    fn stored_bytes(&self) -> u64 {
        self.jobs
            .values()
            .map(|job| match &job.stage {
                Stage::Done { body } => body.len() as u64,
                _ => 0,
            })
            .sum()
    }

    /// Fails the commands no machine took or finished in time, and forgets results kept past
    /// [`KEPT_FOR_S`].
    fn expire(&mut self, now: Timestamp) {
        self.jobs.retain(|_, job| {
            let age = now.seconds_since(job.since);
            let (queued_for, running_for, kept_for) = job.limits();
            let error = match &job.stage {
                Stage::Done { .. } => return age < kept_for,
                Stage::Queued if age >= queued_for => format!(
                    "no fleet machine that runs `{}` took the command within {queued_for} \
                     seconds: none that offers its capability is free now",
                    job.name
                ),
                Stage::Running { machine, .. } if age >= running_for && job.run.is_some() => {
                    format!(
                        "{machine} took the command but sent no result or progress within \
                         {running_for} seconds"
                    )
                }
                Stage::Running { machine, queued_s } if age >= running_for => {
                    let reached = job.progress.as_deref().unwrap_or(
                        "it never said the command stopped, so the command was still running \
                         or the machine could not reach the hub",
                    );
                    format!(
                        "{machine} took the command after {queued_s:.0} seconds in the queue \
                         but sent no result within {running_for} seconds: {reached}"
                    )
                }
                _ => return true,
            };
            job.fail(error, now);
            true
        });
    }

    /// Fails the delegate commands `machine` took and never answered. A machine runs one at a
    /// time and asks again only after it, so its next ask says they stopped: its daemon
    /// restarted, or the command or its result was lost on the way. Returns whether any did.
    fn stop_abandoned(&mut self, machine: &str, now: Timestamp) -> bool {
        let mut stopped = false;
        for job in self.jobs.values_mut().filter(|job| job.run.is_none()) {
            let Stage::Running { machine: m, .. } = &job.stage else {
                continue;
            };
            if m == machine {
                let reached = job
                    .progress
                    .as_ref()
                    .map_or_else(String::new, |line| format!(": {line}"));
                job.fail(
                    format!(
                        "{machine} asked for another command without sending this one's \
                         result, so it stopped; run it again{reached}"
                    ),
                    now,
                );
                stopped = true;
            }
        }
        stopped
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
#[path = "delegations_tests.rs"]
mod tests;
