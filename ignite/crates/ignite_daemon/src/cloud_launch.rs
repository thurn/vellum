//! The cloud launcher: the loop the daemon on the machine `[pool.cloud] launcher` names runs to
//! ask the hub for cloud work on the cloud's behalf, start a cloud session for each ticket it is
//! given, deliver messages to open sessions and give back the tickets of sessions that went
//! silent (see [`ignite_core::protocol::cloud`] and [`ignite_core::cli::cloud`]).
//!
//! Each [`CloudLauncher::round`] does the following:
//!
//! 1. It follows every session it started, from what the hub knows of it (`GET /fleet`'s cloud
//!    part). A ticket the hub no longer counts as open (it landed, was released or closed, or
//!    its reservation lapsed) is forgotten. For the others, [`cloud::watch`] decides: a session
//!    that never traded its code, or posted nothing within 30 minutes of its prompt, has its
//!    ticket given back; one silent for 30 minutes is sent one wake message, and one silent
//!    for 30 more minutes after it has its ticket given back. The session's own comment on its
//!    ticket is a post, as a transcript line is. A progress report from an
//!    attached `ignite` verb of a claimed session counts as a post, since its shell stays
//!    attached to a long check or landing and posts no transcript meanwhile. A claimed session
//!    whose `ignite start` has not recorded a tree is judged by its progress reports alone:
//!    its transcript does not count, so answering the wake message does not keep the ticket.
//!    A Codex thread that claimed its ticket and whose turn the client reports running is active
//!    for two hours from that turn's start, or from when the launcher first saw it running when
//!    the client reports no start. A new `ignite tell` on a claimed ticket is sent to the
//!    session.
//!    A launch that waits for a container the account has no room for has its ticket given back
//!    sooner, and holds back further launches (`cloud_launch_room.rs`).
//! 2. It asks `POST /next` with `cloud: true`, once for each free slot, until the hub gives no
//!    ticket. A reservation becomes a launch:
//!    - `POST /cloud/launches` mints the ticket's one-time code and names its model tier;
//!    - the tier's routine is read from the hub, or created by a turn calling
//!      `RemoteTrigger create` and stored there;
//!    - the launch turn fires the routine, and its reply must be the new session's ID;
//!    - `POST /cloud/sessions` registers the session, which binds it to the code and claims
//!      the ticket for it, so the ticket is in progress from the launch;
//!    - the ticket prompt goes to the session with `claude -p --cloud <id>` on standard input.
//!
//!    A launch that fails at any step gives the ticket back (`POST /cloud/sessions/release`).
//!    A give-back before the worker's first contact names the last stage the launch reached and
//!    the time since the reservation (`cloud_launch_stages.rs`). The Claude provider reports no
//!    session state, so only a prompt that cannot be sent ends its launch early; a Codex thread
//!    whose turn failed or finished does too.
//!    A reservation made for Codex, which only the operator's manual launch makes, is launched
//!    by the native Codex Cloud driver instead (`cloud_launch_codex.rs`).
//!    A routine whose launches failed twice in a row is created again, and so is one whose
//!    stored model is not the tier's model in `ignite.toml` now, or is unknown, and one that
//!    does not clone `[repository] staging`.
//!
//! The launch and create turns are supervised commands, so each has an output log, a hang
//! limit and a cost recorded against the ticket. Their command lines hold no secret. The ticket
//! prompt and messages are never supervised: they go on standard input to a short process, so
//! the code and the text stay out of the supervisor's records and the dashboard.
//!
//! The sessions being followed are kept in `cloud-launches.json` in the Ignite home, so a
//! restarted daemon goes on following them. A session is followed from just before its
//! registration, which claims its ticket. An unfinished launch is kept there as a reservation,
//! which a restarted daemon resumes or gives back (`cloud_launch_reservations.rs`).

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use ignite_core::cli::cloud::{self, Watch, Watched};
use ignite_core::cli::{CliApp, TurnEnd, TurnEvents, UsageSample};
use ignite_core::config::{CloudPool, Config, Os};
use ignite_core::fleet::MAX_CLOUD_SESSIONS;
use ignite_core::ids::{CloudSessionId, MachineId, TicketId};
use ignite_core::protocol::cloud::{
    CloudLaunch, CloudLaunchRequest, CloudProvider, CloudRoutine, CloudSessionRegister,
    CloudSessionRegistered, CloudSessionRelease, CloudSessionReleased, CloudSessionStart,
    CloudSessionStartNoted, CloudStatus, OpenCloudSession,
};
use ignite_core::protocol::hub::{MachineFree, NextReply, Reservation};
use ignite_core::protocol::tickets::TicketDetail;
use ignite_core::time::Timestamp;
use ignite_core::traits::{Clock, Error, Result};

#[path = "cloud_launch_accounts.rs"]
mod accounts;
#[cfg(test)]
#[path = "cloud_launch_accounts_tests.rs"]
mod accounts_tests;
#[path = "cloud_launch_backoff.rs"]
mod backoff;
#[path = "cloud_launch_codex.rs"]
mod codex;
#[cfg(test)]
#[path = "cloud_launch_codex_tests.rs"]
mod codex_tests;
#[cfg(test)]
#[path = "cloud_launch_codex_turn_tests.rs"]
mod codex_turn_tests;
#[path = "cloud_launch_messages.rs"]
mod messages;
#[path = "cloud_launch_program.rs"]
mod program;
#[cfg(test)]
#[path = "cloud_launch_reservation_tests.rs"]
mod reservation_tests;
#[path = "cloud_launch_reservations.rs"]
mod reservations;
#[path = "cloud_launch_room.rs"]
mod room;
#[cfg(test)]
#[path = "cloud_launch_room_tests.rs"]
mod room_tests;
#[cfg(test)]
#[path = "cloud_launch_stage_tests.rs"]
mod stage_tests;
#[path = "cloud_launch_stages.rs"]
mod stages;
#[cfg(test)]
#[path = "cloud_launch_tests.rs"]
mod tests;

#[cfg(test)]
use codex::completed_before_claim_reason;
pub use codex::{CodexCloud, CodexStatus, CodexTurn, PendingCodex, SubmitError, SubmitMode};
pub use program::{ProgramCli, ProgramCodex};
pub use reservations::LaunchDrain;
pub use stages::LaunchTimes;

/// The name the launcher's loop registers under.
pub const LOOP: &str = "ignite-cloud-launch";
/// The file in the Ignite home that holds the sessions being followed.
pub const STATE_FILE: &str = "cloud-launches.json";
/// Launches in a row from one routine that fail before it is created again.
const ROUTINE_FAILURES: u32 = 2;

/// The hub calls the launcher makes, all on the private listener with the machine's token.
pub trait CloudHub: Send + Sync {
    /// `POST /next` on the cloud's behalf.
    fn next(&self, free: &MachineFree) -> Result<NextReply>;
    /// `POST /cloud/launches`.
    fn launch(&self, request: &CloudLaunchRequest) -> Result<CloudLaunch>;
    /// `POST /cloud/sessions`.
    fn register(&self, register: &CloudSessionRegister) -> Result<CloudSessionRegistered>;
    /// `POST /cloud/sessions/started`.
    fn started(&self, start: &CloudSessionStart) -> Result<CloudSessionStartNoted>;
    /// `POST /cloud/sessions/release`.
    fn release(&self, release: &CloudSessionRelease) -> Result<CloudSessionReleased>;
    /// `GET /cloud/routines/<tier>`; `None` when the hub has none.
    fn routine(&self, tier: &str) -> Result<Option<CloudRoutine>>;
    /// `PUT /cloud/routines/<tier>`.
    fn set_routine(&self, tier: &str, routine: &CloudRoutine) -> Result<()>;
    /// The cloud's part of `GET /fleet`.
    fn status(&self) -> Result<CloudStatus>;
    /// The ticket with its comments and metadata, for its tells.
    fn ticket(&self, ticket: &TicketId) -> Result<TicketDetail>;
}

/// How the launcher runs `claude`.
pub trait CloudCli: Send + Sync {
    /// Runs a launch or create turn, `command`, as a supervised command for `ticket`, and
    /// returns its whole output.
    fn turn(&self, ticket: &TicketId, command: &[String]) -> Result<String>;
    /// Runs `command` with `text` on its standard input, and fails with what it printed when it
    /// exits with an error.
    fn send(&self, command: &[String], text: &str) -> Result<()>;
}

/// Records the cost of a launch or create turn against its ticket.
pub type Costs = dyn Fn(&TicketId, &TurnEvents) + Send + Sync;
/// Reports a plan limit observed during a launch or create turn so the hub holds the provider.
pub type PlanLimitHook = dyn Fn(&str, Option<&str>, &[UsageSample]) + Send + Sync;

/// Why the launcher began waiting for progress after a wake attempt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WakeOutcome {
    Delivered,
    Running,
    Limited,
}

/// A session the launcher started and still follows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Followed {
    pub ticket: TicketId,
    pub session: CloudSessionId,
    pub prompted_at: Timestamp,
    pub code_expires_at: Timestamp,
    /// When the wake message was sent, if it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub woken_at: Option<Timestamp>,
    /// Older launcher state only records the time of the attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wake_outcome: Option<WakeOutcome>,
    /// The number of the last `ignite tell` comment looked at; a higher one is sent.
    #[serde(default)]
    pub tell: u64,
    /// When the launcher first saw the Codex thread's latest turn running, kept until it sees
    /// the turn not running. It stands in for the turn's start when the provider reports none,
    /// so a running turn's window has a fixed start rather than one that moves with each read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running_seen_at: Option<Timestamp>,
    /// Whether this session has been seen claimed at the hub. Ensures a session clears pre-claim
    /// backoff only once on claim, and is not counted as an unclaimed half-open probe afterward.
    #[serde(default)]
    pub claimed: bool,
    /// Whether the launch has gone without contact for longer than launches usually need.
    #[serde(default)]
    pub overdue: bool,
    /// Whether the launch is known to compete for a container: it went past the number of
    /// sessions the account last had room for, or another launch was overdue with it.
    #[serde(default)]
    pub crowded: bool,
    /// How far the launch got, and when; `None` for a session followed before this was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch: Option<LaunchTimes>,
}

impl Followed {
    /// The cloud provider name (`"claude"` or `"codex"`) of this session.
    pub(super) fn provider(&self) -> &'static str {
        if self.session.is_codex_thread() {
            CloudProvider::Codex.as_str()
        } else {
            PROVIDER
        }
    }
}

/// What `cloud-launches.json` holds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct State {
    sessions: Vec<Followed>,
    /// Launches in a row that failed, by routine.
    #[serde(default)]
    failures: BTreeMap<String, u32>,
    /// Codex launches whose prompt has not been seen admitted yet.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pending: Vec<PendingCodex>,
    /// Launch failure cooldowns, by cloud provider name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    provider_backoff: BTreeMap<String, backoff::ProviderBackoff>,
    /// Consecutive pre-claim failure cooldown and circuit-breaker state, by cloud provider name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    preclaim_backoff: BTreeMap<String, backoff::PreclaimBackoff>,
    /// Seconds from the reservation to the first contact of the latest Claude launches.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    contacts: Vec<f64>,
    /// How many Claude sessions ran when a launch last had to wait for a container.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    full: Option<room::Full>,
    /// Reservations whose launch is not finished.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    reservations: Vec<reservations::Held>,
}

/// The launcher of the machine it runs on.
pub struct CloudLauncher {
    /// The provider whose account the sessions run in, `claude` or a further account's name.
    provider: String,
    cloud: CloudPool,
    config: Config,
    machine: MachineId,
    os: Os,
    hub: Arc<dyn CloudHub>,
    cli: Arc<dyn CloudCli>,
    codex: Option<Arc<dyn CodexCloud>>,
    clock: Arc<dyn Clock>,
    costs: Box<Costs>,
    on_plan_limit: Option<Box<PlanLimitHook>>,
    state_file: PathBuf,
    state: Mutex<State>,
    gate: reservations::Gate,
}

/// What [`CloudLauncher::new`] is built from, besides the configuration.
pub struct LauncherParts {
    /// The provider whose account the launcher starts sessions in ([`CloudLauncher::providers`]).
    pub provider: String,
    /// The machine the launcher runs on, which asks the hub as itself.
    pub machine: MachineId,
    pub os: Os,
    pub hub: Arc<dyn CloudHub>,
    pub cli: Arc<dyn CloudCli>,
    /// The native Codex Cloud client, when `[pool.cloud.codex]` names one.
    pub codex: Option<Arc<dyn CodexCloud>>,
    pub clock: Arc<dyn Clock>,
    pub costs: Box<Costs>,
    /// Called when a launch turn hits a plan limit so the daemon can post a hub usage hold.
    pub on_plan_limit: Option<Box<PlanLimitHook>>,
    /// The Ignite home, which holds [`STATE_FILE`].
    pub home: PathBuf,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The Claude service, which keys this launcher's own state whatever its account.
const PROVIDER: &str = "claude";

impl CloudLauncher {
    /// Whether the machine named `hostname` launches cloud sessions: `ignite.toml` has a
    /// `[pool.cloud]` that names it as its launcher. Hostnames are compared without regard to
    /// case, as [`Config::machine`] compares them.
    pub fn launches(config: &Config, hostname: &str) -> bool {
        config
            .pool
            .cloud
            .as_ref()
            .is_some_and(|cloud| cloud.launcher.eq_ignore_ascii_case(hostname))
    }

    /// The launcher of one account for the machine named `hostname`, or `None` when that launches
    /// no session ([`CloudLauncher::launches`]) or the account is not configured. It goes on
    /// following the sessions its state file names.
    pub fn new(config: &Config, hostname: &str, parts: LauncherParts) -> Option<CloudLauncher> {
        if !Self::launches(config, hostname) {
            return None;
        }
        let cloud = accounts::settings(config, &parts.provider)?;
        let state_file = parts.home.join(accounts::state_file(&parts.provider));
        let state = fs::read(&state_file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Some(CloudLauncher {
            provider: parts.provider,
            cloud,
            config: config.clone(),
            machine: parts.machine,
            os: parts.os,
            hub: parts.hub,
            cli: parts.cli,
            codex: parts.codex,
            clock: parts.clock,
            costs: parts.costs,
            on_plan_limit: parts.on_plan_limit,
            state_file,
            state: Mutex::new(state),
            gate: reservations::Gate::default(),
        })
    }

    /// The cloud's settings this launcher runs with.
    pub fn cloud(&self) -> &CloudPool {
        &self.cloud
    }

    /// The sessions the launcher follows now.
    pub fn followed(&self) -> Vec<Followed> {
        lock(&self.state).sessions.clone()
    }

    /// Runs one round: follows the open sessions, then asks for a ticket and launches a session
    /// for it, again and again, until the hub gives none or a launch starts no session. The hub
    /// holds the session cap, so the round fills every free slot. It used to ask for one ticket
    /// per round, so slots freed together were refilled one round at a time.
    ///
    /// Returns the hub's reason when it gave no ticket, or `None` when a launch failed (the next
    /// round tries again). Returns the error that stopped the round.
    pub fn round(&self) -> Result<Option<String>> {
        self.settle_reservations();
        self.follow()?;
        for _ in 0..MAX_CLOUD_SESSIONS {
            let Some(_pass) = self.gate.enter() else {
                return Ok(Some(
                    "no launch starts while the daemon restarts".to_owned(),
                ));
            };
            let ask = self.ask();
            if ask
                .room
                .as_ref()
                .is_none_or(|room| room.providers.is_empty())
            {
                return Ok(Some(self.backoff_reason(self.now())));
            }
            match self.hub.next(&ask)? {
                NextReply::Reserved(reservation) => {
                    let provider = self.cloud.service(reservation.provider.as_deref());
                    let before = self.launched();
                    self.launch(&reservation);
                    // A launch that failed gave its ticket back, and the hub may give the same
                    // ticket again at once; back off this provider instead of thrashing every round.
                    if self.launched() <= before {
                        if let Some(provider) = provider {
                            self.record_provider_failure(provider.as_str());
                        }
                        return Ok(None);
                    }
                    if let Some(provider) = provider {
                        self.clear_provider_failure(provider.as_str());
                    }
                }
                NextReply::Nothing(reason) => {
                    let base = reason.unwrap_or_else(|| "the hub gave no reason".to_owned());
                    let note = match self.active_backoff_summary(self.now()) {
                        Some(backoff) => format!("{base}; {backoff}"),
                        None => base,
                    };
                    return Ok(Some(note));
                }
            }
        }
        Ok(None)
    }

    /// The sessions launched and followed, Codex launches whose prompt is pending among them.
    fn launched(&self) -> usize {
        let state = lock(&self.state);
        state.sessions.len() + state.pending.len()
    }

    fn now(&self) -> Timestamp {
        self.clock.now()
    }

    fn program(&self) -> Vec<String> {
        vec![self.cloud.program.clone()]
    }

    fn save(&self, state: &State) {
        let saved = serde_json::to_vec_pretty(state)
            .map_err(|e| Error::Invalid(e.to_string()))
            .and_then(|bytes| {
                let partial = self.state_file.with_extension("json.partial");
                fs::write(&partial, bytes)
                    .and_then(|()| fs::rename(&partial, &self.state_file))
                    .map_err(|e| Error::Io(e.to_string()))
            });
        if let Err(error) = saved {
            eprintln!("ignite: the cloud launcher's state was not saved: {error}");
        }
    }

    /// Changes the state and saves it.
    fn update<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let mut state = lock(&self.state);
        let result = change(&mut state);
        self.save(&state);
        result
    }

    /// Runs a launch or create turn and records its cost against the ticket.
    fn turn(&self, ticket: &TicketId, command: &[String]) -> String {
        let output = self.cli.turn(ticket, command).unwrap_or_else(|error| {
            eprintln!("ignite: a cloud launch turn for {ticket} did not run: {error}");
            String::new()
        });
        let events = ignite_core::cli::claude::Claude.read(&output);
        (self.costs)(ticket, &events);
        if let TurnEnd::PlanLimit { window } =
            ignite_core::cli::claude::Claude.classify(&events, None)
            && let Some(on_plan_limit) = &self.on_plan_limit
        {
            on_plan_limit(&self.provider, window.as_deref(), &events.usage);
        }
        output
    }

    /// The routine `tier`'s sessions start from: the hub's, unless its launches failed twice in
    /// a row, it runs another model than `model` (the tier's model in `ignite.toml` now, or a
    /// model it never recorded), or it clones another branch than `[repository] staging`, or
    /// else a new one, which the hub then keeps. A routine fixes the model and the branch of
    /// every session it starts, so a stale one would go on running the old model, or starting
    /// sessions with the hooks and setup of an old branch, with no sign of it.
    fn routine(&self, ticket: &TicketId, tier: &str, model: &str) -> Result<CloudRoutine> {
        let revision = self.config.repository.staging.as_str();
        let stored = self.hub.routine(&self.routine_key(tier))?;
        if let Some(routine) = &stored {
            let failures = lock(&self.state).failures.get(&routine.id).copied();
            let current = routine.model.as_deref() == Some(model)
                && routine.revision.as_deref() == Some(revision);
            if current && failures.unwrap_or(0) < ROUTINE_FAILURES {
                return Ok(routine.clone());
            }
            self.update(|state| state.failures.remove(&routine.id));
        }
        let launch_model = self.launch_model()?;
        let body = cloud::routine_body(
            &self.cloud,
            tier,
            model,
            revision,
            &crate::clid::new_uuid()?,
        );
        let command = cloud::create_command(&self.program(), &launch_model, &body);
        let output = self.turn(ticket, &command);
        let id = cloud::routine_in(&cloud::reply(&output)).ok_or_else(|| {
            Error::Invalid("the turn that creates a routine named no routine".to_owned())
        })?;
        let routine = CloudRoutine {
            id,
            created_at: self.now(),
            model: Some(model.to_owned()),
            revision: Some(revision.to_owned()),
        };
        self.hub.set_routine(&self.routine_key(tier), &routine)?;
        Ok(routine)
    }

    /// Starts a session for the cloud's reservation of a ticket and sends it the ticket
    /// prompt, or gives the ticket back.
    fn launch(&self, reservation: &Reservation) {
        let ticket = &reservation.ticket;
        let mut times = LaunchTimes::new(self.now());
        self.hold_reservation(reservation, &times);
        match self.cloud.service(reservation.provider.as_deref()) {
            Some(CloudProvider::Claude) => {}
            Some(CloudProvider::Codex) => return self.launch_codex(reservation),
            None => {
                let reason = format!(
                    "the reservation is for the unknown provider {}",
                    reservation.provider.as_deref().unwrap_or_default()
                );
                return self.give_back(ticket, None, &reason);
            }
        }
        let request = CloudLaunchRequest {
            ticket: ticket.clone(),
            reservation: reservation.code.clone(),
            provider: CloudProvider::Claude,
            session: None,
        };
        let launch = match self.hub.launch(&request) {
            Ok(launch) => launch,
            Err(error) => return self.give_back(ticket, None, &format!("no code: {error}")),
        };
        let Some(model) = self.session_model(&launch.tier) else {
            let reason = format!(
                "[pool.models.{}] has no model for {}",
                self.provider, launch.tier
            );
            return self.give_back(ticket, None, &reason);
        };
        let routine = match self.routine(ticket, &launch.tier, &model) {
            Ok(routine) => routine,
            Err(error) => {
                let reason = format!("no routine for {}: {error}", launch.tier);
                return self.give_back(ticket, None, &times.note(&reason, self.now()));
            }
        };
        let session = match self.launch_model().and_then(|launch_model| {
            let command = cloud::launch_command(&self.program(), &launch_model, &routine.id);
            let output = self.turn(ticket, &command);
            cloud::session_in(&cloud::reply(&output)).map_err(Error::Invalid)
        }) {
            Ok(session) => session,
            Err(error) => {
                self.update(|state| *state.failures.entry(routine.id.clone()).or_default() += 1);
                let reason = times.note(&error.to_string(), self.now());
                return self.give_back(ticket, None, &reason);
            }
        };
        times.routine(self.now());
        self.name_session(ticket, &session, &routine, &times);
        self.update(|state| state.failures.remove(&routine.id));
        self.prompt(&launch, &session, &routine, times);
    }

    /// Registers the session started for `launch` and sends it the ticket prompt.
    ///
    /// The registration claims the ticket for the session at the hub, and no reservation lapses
    /// to give it back after that, so the session is followed from before it is registered: a
    /// daemon restarted in between still watches it and gives the ticket back if it never starts.
    fn prompt(
        &self,
        launch: &CloudLaunch,
        session: &CloudSessionId,
        routine: &CloudRoutine,
        mut times: LaunchTimes,
    ) {
        let ticket = &launch.ticket;
        let followed = Followed {
            ticket: ticket.clone(),
            session: session.clone(),
            prompted_at: self.now(),
            code_expires_at: launch.code_expires_at,
            woken_at: None,
            wake_outcome: None,
            tell: 0,
            running_seen_at: None,
            claimed: false,
            overdue: false,
            crowded: self.launches_at_full(),
            launch: Some(times.clone()),
        };
        self.update(|state| state.sessions.push(followed.clone()));
        let forget = || self.update(|state| state.sessions.retain(|s| s.ticket != *ticket));
        let register = CloudSessionRegister {
            ticket: ticket.clone(),
            session: session.clone(),
            tier: launch.tier.clone(),
            routine: routine.id.clone(),
            started_at: self.now(),
        };
        match self.hub.register(&register) {
            Ok(registered) if registered.accepted => self.drop_reservation(ticket),
            Ok(_) => {
                self.drop_reservation(ticket);
                forget();
                return eprintln!(
                    "ignite: {session} is not sent {ticket}: its reservation ended first"
                );
            }
            Err(error) => {
                forget();
                let reason = format!("the session {session} was not registered: {error}");
                return self.give_back(ticket, Some(session), &reason);
            }
        }
        let prompt = cloud::ticket_prompt(launch, &cloud::guide_opening());
        let command = cloud::send_command(&self.program(), session);
        if let Err(error) = self.cli.send(&command, &prompt) {
            let reason = format!("the ticket prompt did not reach {session}: {error}");
            let reason = times.note(&reason, self.now());
            if self
                .release_cloud_hold(ticket, Some(session), &reason, false, None)
                .is_some()
            {
                forget();
            }
            return;
        }
        times.prompt(self.now());
        self.change(&followed, |s| s.launch = Some(times));
        eprintln!("ignite: {ticket} launched in the cloud as {session}");
    }

    /// Follows every session the launcher started (see the module's documentation).
    fn follow(&self) -> Result<()> {
        self.reconcile_pending();
        let followed = self.followed();
        if followed.is_empty() {
            return Ok(());
        }
        let status = self.hub.status()?;
        for session in followed {
            let open = status.sessions.iter().find(|open| {
                open.ticket == session.ticket
                    && open
                        .session
                        .as_deref()
                        .is_none_or(|id| id == session.session.as_str())
            });
            let keep = match open {
                Some(open) => self.follow_one(&session, open),
                None => false,
            };
            if !keep {
                self.update(|state| {
                    state
                        .sessions
                        .retain(|s| s.ticket != session.ticket || s.session != session.session);
                });
            }
        }
        self.note_overdue();
        Ok(())
    }

    /// Acts on one open session. Returns whether to go on following it.
    fn follow_one(&self, session: &Followed, open: &OpenCloudSession) -> bool {
        let now = self.now();
        let provider = session.provider();
        let started_at = open.session.is_some().then_some(open.since);
        let claimed_at = Self::contact(open);
        let contact_s = self.note_contact(session, open);
        if claimed_at.is_some() && !session.claimed {
            self.change(session, |s| s.claimed = true);
            self.clear_preclaim_failure(provider);
            self.note_started(session, contact_s);
        }
        let mut watched = Watched {
            prompted_at: session.prompted_at,
            code_expires_at: session.code_expires_at,
            claimed_at,
            last_post: open.last_post,
            last_progress: open.last_progress,
            woken_at: session.woken_at,
            started: open.session.is_some(),
            running_since: None,
        };
        let mut turn = None;
        let mut session = session.clone();
        if session.session.is_codex_thread() {
            turn = self.codex_turn(&session);
            // Before anything below gives the ticket back, so a failed launch keeps its start.
            session = self.note_provider_start(&session, turn.as_ref());
            watched.running_since = self.turn_start(&session, turn.as_ref(), now);
            if claimed_at.is_none() {
                session = self.note_turn(&session, turn.as_ref(), now);
            }
        }
        let session = &session;
        // A give-back before the worker claimed names how far the launch got.
        let note = |reason: String| match claimed_at {
            None => self.stage_note(session, turn.as_ref(), reason),
            Some(_) => reason,
        };
        if session.session.is_codex_thread() {
            match &turn {
                Some(CodexTurn::Failed { reason }) => {
                    let reason = note(codex::failed_turn_reason(
                        &session.session,
                        &session.ticket,
                        reason,
                        claimed_at.is_none(),
                    ));
                    if claimed_at.is_none() {
                        return self.release_ended_turn(session, &reason);
                    }
                    // The hub checks the claim and includes the work it received before release.
                    // After a refusal, reread the claim and the turn in the next round.
                    return self.release_cloud_hold(
                        &session.ticket,
                        Some(&session.session),
                        &reason,
                        false,
                        Some(open),
                    ) != Some(true);
                }
                Some(CodexTurn::Completed { summary }) if started_at.is_none() => {
                    let reason = note(codex::completed_before_claim_reason(
                        &session.session,
                        &session.ticket,
                        summary.as_deref(),
                    ));
                    return self.release_ended_turn(session, &reason);
                }
                _ => {}
            }
        }
        if claimed_at.is_none()
            && let Some(reason) = self.waited_too_long(session, now)
        {
            let id = Some(&session.session);
            // The hub refuses when the session has made contact since the status was read, and
            // the next round follows it as working.
            return self.release_cloud_hold(&session.ticket, id, &note(reason), true, None)
                != Some(true);
        }
        match cloud::watch(&watched, now) {
            Watch::Release(reason) => {
                let reason = note(self.silence_reason(session, reason));
                // A failed write leaves the session under watch. Read its progress again
                // next round before deciding whether it is still silent.
                let id = Some(&session.session);
                if self.release_cloud_hold(&session.ticket, id, &reason, false, Some(open))
                    != Some(true)
                {
                    return true;
                }
                if claimed_at.is_none() {
                    self.note_never_started(session, &reason);
                }
                return false;
            }
            Watch::Wake => self.wake(session, turn.as_ref(), now),
            Watch::Wait => {}
        }
        if let Some(started_at) = started_at {
            self.deliver_tell(session, started_at);
        }
        true
    }

    /// When the running turn `turn` of `session` started: the provider's start, or else when the
    /// launcher first saw it running, which is saved the first time. A turn seen not running
    /// clears that, and a status that could not be read keeps it.
    fn turn_start(
        &self,
        session: &Followed,
        turn: Option<&CodexTurn>,
        now: Timestamp,
    ) -> Option<Timestamp> {
        let seen = match turn {
            Some(CodexTurn::Running { .. }) => Some(session.running_seen_at.unwrap_or(now)),
            Some(_) => None,
            None => session.running_seen_at,
        };
        if seen != session.running_seen_at {
            self.change(session, |s| s.running_seen_at = seen);
        }
        match turn {
            Some(CodexTurn::Running { started_at }) => started_at.or(seen),
            _ => None,
        }
    }

    /// Changes the followed session `session` names.
    fn change(&self, session: &Followed, change: impl FnOnce(&mut Followed)) {
        self.update(|state| {
            if let Some(found) = state
                .sessions
                .iter_mut()
                .find(|s| s.ticket == session.ticket && s.session == session.session)
            {
                change(found);
            }
        });
    }
}
