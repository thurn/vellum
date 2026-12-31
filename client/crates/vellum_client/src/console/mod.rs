//! The debug console service thread.
//!
//! `ConsoleService` runs `Game` and `Process` commands on its own thread so the frame thread
//! never blocks on session locks or game-thread pauses. `Client` commands are queued to the
//! frame thread with a 2-second timeout. When no live game is running and an offline save path
//! is configured, `Game` commands load the save synchronously on the service thread, run the
//! command, and write the updated save back to disk.

mod commands;
mod complete;
mod game_host;
mod handle;
mod inspect;
mod offline;
#[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
pub mod socket;
mod status;

use complete::completion_context;
pub use handle::ConsoleHandle;
use handle::clamp_char_boundary;
pub use status::{ClientStatus, TableSceneStatus};

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use app_client::Input;
use offline::{pause_error_reply, read_offline_save, run_on_offline_save};
use vellum_console::{Completer, Completions, ParsedCommand, Registry, Reply, Scope, parse_line};
use vellum_host::{Handle, Inbox, spawn_named};
use vellum_session::protocol::PlayerView;
use vellum_session::{
    Game, InspectSnapshot, PauseError, PauseGuard, Sessions, inspect_replay_file,
};

use crate::session::{SharedSessions, attraction_lists, decklist_records};

/// Name of the console service thread in `vellum_threads`.
pub const THREAD: &str = "console service";

/// Maximum time a `Game` command waits for the game thread to pause and answer.
pub const GAME_TIMEOUT: Duration = Duration::from_secs(2);

/// Maximum time a `Client` command waits for the frame thread to answer.
pub const CLIENT_TIMEOUT: Duration = Duration::from_secs(2);

/// Maximum time `abandon` waits for the game thread to stop before detaching it as leaked.
pub const ABANDON_TIMEOUT: Duration = Duration::from_secs(2);

/// A `Client`-scoped command queued from the console service thread to the frame thread.
pub struct ClientCommand {
    pub command: ParsedCommand,
    pub reply: Sender<Reply>,
}

/// Execution context passed to every registered console command runner on the service thread.
pub struct ConsoleContext {
    sessions: SharedSessions,
    inbox: Inbox,
    replays_dir: Option<PathBuf>,
    offline_save: Option<PathBuf>,
    client_status: Arc<Mutex<ClientStatus>>,
    last_view: Arc<Mutex<Option<PlayerView>>>,
    cached_offline: Option<(PathBuf, Arc<InspectSnapshot>)>,
    client_queue: Arc<Mutex<VecDeque<ClientCommand>>>,
    platform_queue: Arc<Mutex<VecDeque<app_client::command::Request>>>,
    transcript: Arc<Mutex<VecDeque<String>>>,
    frame_host: Arc<Mutex<Option<u32>>>,
    game_timeout: Duration,
    client_timeout: Duration,
    abandon_timeout: Duration,
}

impl ConsoleContext {
    /// Returns a handle to the live [`Sessions`], if one is attached.
    #[must_use]
    pub fn sessions(&self) -> Option<Arc<Sessions>> {
        self.sessions.get()
    }

    /// Whether the session is joined to a game another player's app hosts. Only that app runs
    /// the game, so this app has none to rewind or resume.
    #[must_use]
    pub fn joined(&self) -> bool {
        self.sessions.is_joined()
    }

    /// Returns the host inbox used to wake the frame thread or deliver inputs.
    #[must_use]
    pub fn inbox(&self) -> &Inbox {
        &self.inbox
    }

    /// Returns the replay directory, if configured.
    #[must_use]
    pub fn replays_dir(&self) -> Option<&Path> {
        self.replays_dir.as_deref()
    }

    /// Returns the offline save path for recovery/offline `Game` commands, if configured.
    #[must_use]
    pub fn offline_save(&self) -> Option<&Path> {
        self.offline_save.as_deref()
    }

    /// Returns the data folder (parent of `replays_dir`), if configured.
    pub(super) fn data_dir(&self) -> Option<&Path> {
        self.replays_dir.as_deref().and_then(Path::parent)
    }

    /// Clears the recovery marker on disk (if `data_dir` is known) and clears the recovery reason
    /// reported by `status`.
    pub(super) fn clear_recovery(&self) {
        if let Some(dir) = self.data_dir() {
            let _ = vellum_update::RecoveryMarker::delete(dir);
        }
        self.client_status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recovery_reason = None;
    }

    /// Sends an input event directly to the client's inbox.
    pub(super) fn send_input(&self, input: app_client::Input) {
        self.inbox.send(input);
    }

    /// The attached frame thread's desktop interface version, or zero for other hosts.
    fn frame_host(&self) -> Option<u32> {
        *self
            .frame_host
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Queues a platform request to be polled by the host on the next frame.
    pub(super) fn send_platform_request(&self, request: app_client::command::Request) {
        self.platform_queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(request);
        self.inbox.send(Input::Nudge);
    }

    /// Returns the accumulated console transcript (up to 500 lines) as plain text.
    pub(super) fn transcript_text(&self) -> String {
        offline::read_transcript(&self.transcript)
    }

    fn record_command(&self, line: &str) {
        offline::push_command(&self.transcript, line);
    }

    fn record_reply(&self, reply: &Reply) {
        offline::push_reply(&self.transcript, reply);
    }

    /// Returns a snapshot of the client's screen and recovery metadata.
    #[must_use]
    pub fn client_status(&self) -> ClientStatus {
        self.client_status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Returns the last [`PlayerView`] drawn by the client, if any.
    #[must_use]
    pub fn last_view(&self) -> Option<PlayerView> {
        self.last_view
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Returns the latest [`InspectSnapshot`] from the live game or cached offline/panicked
    /// save replay without waiting on the game thread.
    ///
    /// # Errors
    ///
    /// Returns a console [`Reply`] if no game/save is available or replaying the save fails.
    pub fn inspect_snapshot(&mut self) -> Result<Arc<InspectSnapshot>, Reply> {
        if let Some(sessions) = self.sessions() {
            sessions.enable_inspect();
            let status = sessions.status();
            if status.session.is_some() {
                if let Some(snap) = sessions.inspect_snapshot() {
                    return Ok(snap);
                }
                if matches!(
                    status.thread_state,
                    vellum_session::ThreadState::Inline
                        | vellum_session::ThreadState::WaitingForHuman
                        | vellum_session::ThreadState::Paused
                ) && let Ok(snap) = sessions.with_paused_game(self.game_timeout, |game| {
                    Arc::new(game.inspect_snapshot_now())
                }) {
                    return Ok(snap);
                }
                return Err(Reply::err("no inspection snapshot available yet"));
            }
        }
        let path = self
            .offline_save
            .clone()
            .or_else(|| self.sessions().and_then(|s| s.status().replay));
        let Some(path) = path else {
            return Err(Reply::err(
                "no game in progress; run `resume` to load a saved game",
            ));
        };
        if let Some((cached_path, snap)) = &self.cached_offline
            && *cached_path == path
        {
            return Ok(Arc::clone(snap));
        }
        let snap = Arc::new(
            inspect_replay_file(
                &vellum_cards::CARDS,
                &path,
                crate::sync::BUDGET,
                vellum_cards::SHORTCUTS,
            )
            .map_err(Reply::err)?,
        );
        self.cached_offline = Some((path, Arc::clone(&snap)));
        Ok(snap)
    }

    /// Returns the configured timeout for `abandon`.
    #[must_use]
    pub fn abandon_timeout(&self) -> Duration {
        self.abandon_timeout
    }

    /// Pauses the live game thread up to `game_timeout`.
    ///
    /// # Errors
    ///
    /// Returns a console [`Reply`] naming what failed and suggesting the next command.
    pub fn pause_game(&self) -> Result<PauseGuard, Reply> {
        let Some(sessions) = self.sessions() else {
            return Err(Reply::err("no session is attached"));
        };
        sessions.pause(self.game_timeout).map_err(pause_error_reply)
    }

    /// Runs `f` with exclusive `&mut Game` access. Against a live game, sends `Pause`/`WithGame`
    /// to the game thread with a 2-second timeout. With no live game and an offline save path,
    /// loads the save synchronously on the service thread, runs `f`, and writes the save back.
    ///
    /// # Errors
    ///
    /// Returns a console [`Reply`] on timeout, missing game, or save load/write failure.
    pub fn with_game<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, Reply> {
        if let Some(sessions) = self.sessions() {
            match sessions.with_paused_game(self.game_timeout, f) {
                Ok(value) => return Ok(value),
                Err(PauseError::NoGame) => {
                    // Fall through to offline save mode if configured.
                    return Err(Reply::err(
                        "no game in progress; run `resume` to load a saved game",
                    ));
                }
                Err(err) => return Err(pause_error_reply(err)),
            }
        }
        Err(Reply::err(
            "no game in progress; run `resume` to load a saved game",
        ))
    }

    /// Runs `f` against the live game if one is running, or loads `offline_save` synchronously
    /// on the service thread, runs `f`, and writes the updated replay back to disk.
    ///
    /// # Errors
    ///
    /// Returns a console [`Reply`] on timeout, missing game/save, or save load/write failure.
    pub fn with_game_or_save<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, Reply> {
        let has_live = self
            .sessions()
            .is_some_and(|sessions| sessions.status().session.is_some());
        if has_live {
            return self.with_game(f);
        }
        let Some(path) = self.offline_save.clone() else {
            return Err(Reply::err(
                "no game in progress; run `resume` to load a saved game",
            ));
        };
        self.cached_offline = None;
        run_on_offline_save(&path, f)
    }

    /// Runs `f` against the live game (publishing any returned [`vellum_session::PlayerView`]) or
    /// loads `offline_save`, runs `f`, and writes the updated replay back to disk.
    ///
    /// # Errors
    ///
    /// Returns a console [`Reply`] on timeout, missing game/save, or save load/write failure.
    pub fn edit_game_or_save<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> (R, Option<vellum_session::PlayerView>) + Send + 'static,
    ) -> Result<R, Reply> {
        if let Some(sessions) = self.sessions()
            && sessions.status().session.is_some()
        {
            return sessions
                .with_game_and_publish(self.game_timeout, f)
                .map_err(pause_error_reply);
        }
        let Some(path) = self.offline_save.clone() else {
            return Err(Reply::err(
                "no game in progress; run `resume` to load a saved game",
            ));
        };
        self.cached_offline = None;
        run_on_offline_save(&path, |game| f(game).0)
    }

    /// Runs a read-only query `f` against the live game or `offline_save` without writing the
    /// save back to disk.
    ///
    /// # Errors
    ///
    /// Returns a console [`Reply`] on timeout, missing game/save, or save load failure.
    pub fn read_game_or_save<R: Send + 'static>(
        &mut self,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, Reply> {
        let has_live = self
            .sessions()
            .is_some_and(|sessions| sessions.status().session.is_some());
        if has_live {
            return self.with_game(f);
        }
        let Some(path) = self.offline_save.clone() else {
            return Err(Reply::err(
                "no game in progress; run `resume` to load a saved game",
            ));
        };
        read_offline_save(&path, f)
    }

    /// Sends card records for the current game's decklists to the host inbox so resumed games
    /// have their card faces prepared.
    pub(crate) fn send_current_cards(&self) {
        let Some(sessions) = self.sessions() else {
            return;
        };
        let Some(replay) = sessions.current_replay() else {
            return;
        };
        let printings = vellum_session::printings::printings_of(&replay.decks);
        let attractions = attraction_lists(&replay.supplements);
        let lists: Vec<_> = (replay.decks.into_iter())
            .chain(replay.sideboards)
            .chain(attractions)
            .collect();
        let mut records = decklist_records(&lists);
        vellum_session::card_records::add_printings(&mut records, printings);
        self.inbox.send(Input::Cards(Box::new(records)));
    }

    fn dispatch_client(&self, command: ParsedCommand) -> Reply {
        if self.frame_host().is_none() {
            return Reply::err("no client frame thread is attached");
        }
        let (reply_tx, reply_rx) = channel();
        {
            let mut queue = self
                .client_queue
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            queue.push_back(ClientCommand {
                command,
                reply: reply_tx,
            });
        }
        // Wake the frame thread so it drains `client_queue` promptly.
        self.inbox.wake();
        match reply_rx.recv_timeout(self.client_timeout) {
            Ok(reply) => reply,
            Err(RecvTimeoutError::Timeout) => Reply::err(
                "client frame thread did not answer within 2s; try `status` or `restart`",
            ),
            Err(RecvTimeoutError::Disconnected) => {
                Reply::err("client frame thread closed before answering")
            }
        }
    }
}

pub(super) enum ServiceWork {
    Line(String, Sender<Reply>),
    Complete(String, usize, Sender<Completions>),
    WithGame(Box<dyn FnOnce(&mut ConsoleContext) + Send>),
    #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
    Edit(String, Sender<crate::live::Answer>),
    Shutdown,
}

/// Owns the console service thread and lets callers submit commands without blocking the frame
/// thread.
pub struct ConsoleService {
    sessions: SharedSessions,
    sender: Option<Sender<ServiceWork>>,
    thread: Option<Handle<()>>,
    client_status: Arc<Mutex<ClientStatus>>,
    last_view: Arc<Mutex<Option<PlayerView>>>,
    client_queue: Arc<Mutex<VecDeque<ClientCommand>>>,
    platform_queue: Arc<Mutex<VecDeque<app_client::command::Request>>>,
    transcript: Arc<Mutex<VecDeque<String>>>,
    frame_host: Arc<Mutex<Option<u32>>>,
}

impl ConsoleService {
    /// Starts the console service thread backed by `sessions`, `inbox`, and optional `replays_dir`.
    #[must_use]
    pub fn new(sessions: SharedSessions, inbox: Inbox, replays_dir: Option<PathBuf>) -> Self {
        Self::start(
            sessions,
            inbox,
            replays_dir,
            None,
            GAME_TIMEOUT,
            CLIENT_TIMEOUT,
            ABANDON_TIMEOUT,
        )
    }

    /// Starts the console service thread directly attached to a single `Arc<Sessions>`.
    #[must_use]
    pub fn for_sessions(
        sessions: Arc<Sessions>,
        inbox: Inbox,
        replays_dir: Option<PathBuf>,
    ) -> Self {
        Self::new(SharedSessions::new(sessions), inbox, replays_dir)
    }

    /// Starts the console service thread with an offline save path for running `Game` commands
    /// when no live game is in progress (recovery mode or offline save mode).
    #[must_use]
    pub fn with_offline_save(
        sessions: SharedSessions,
        inbox: Inbox,
        replays_dir: Option<PathBuf>,
        offline_save: PathBuf,
    ) -> Self {
        Self::start(
            sessions,
            inbox,
            replays_dir,
            Some(offline_save),
            GAME_TIMEOUT,
            CLIENT_TIMEOUT,
            ABANDON_TIMEOUT,
        )
    }

    /// Starts the console service thread with custom timeouts (for fast timeout tests).
    #[must_use]
    pub fn with_timeouts(
        sessions: SharedSessions,
        inbox: Inbox,
        replays_dir: Option<PathBuf>,
        game_timeout: Duration,
        client_timeout: Duration,
        abandon_timeout: Duration,
    ) -> Self {
        Self::start(
            sessions,
            inbox,
            replays_dir,
            None,
            game_timeout,
            client_timeout,
            abandon_timeout,
        )
    }

    fn start(
        sessions: SharedSessions,
        inbox: Inbox,
        replays_dir: Option<PathBuf>,
        offline_save: Option<PathBuf>,
        game_timeout: Duration,
        client_timeout: Duration,
        abandon_timeout: Duration,
    ) -> Self {
        if let Some(s) = sessions.get() {
            s.enable_inspect();
        }
        let client_status = Arc::new(Mutex::new(ClientStatus {
            screen: "start".to_owned(),
            ..ClientStatus::default()
        }));
        let last_view = Arc::new(Mutex::new(None));
        let client_queue = Arc::new(Mutex::new(VecDeque::new()));
        let platform_queue = Arc::new(Mutex::new(VecDeque::new()));
        let transcript = Arc::new(Mutex::new(VecDeque::new()));
        let frame_host = Arc::new(Mutex::new(None));
        let (sender, receiver) = channel::<ServiceWork>();
        let mut ctx = ConsoleContext {
            sessions: sessions.clone(),
            inbox,
            replays_dir,
            offline_save,
            client_status: Arc::clone(&client_status),
            last_view: Arc::clone(&last_view),
            cached_offline: None,
            client_queue: Arc::clone(&client_queue),
            platform_queue: Arc::clone(&platform_queue),
            transcript: Arc::clone(&transcript),
            frame_host: Arc::clone(&frame_host),
            game_timeout,
            client_timeout,
            abandon_timeout,
        };
        let thread = spawn_named(THREAD, move || {
            let registry = build_registry();
            let mut last_command: Option<String> = None;
            #[cfg(all(any(unix, windows), not(any(target_os = "ios", target_os = "android"))))]
            let mut terminals = socket::editor::Terminals::default();
            for work in receiver {
                match work {
                    ServiceWork::Line(line, reply_tx) => {
                        ctx.record_command(&line);
                        let reply = execute_line(&registry, &line, &mut last_command, &mut ctx);
                        ctx.record_reply(&reply);
                        let _ = reply_tx.send(reply);
                        ctx.inbox.wake();
                    }
                    ServiceWork::Complete(line, cursor, reply_tx) => {
                        let completions = complete_line(&registry, &line, cursor, &mut ctx);
                        let _ = reply_tx.send(completions);
                    }
                    ServiceWork::WithGame(f) => {
                        f(&mut ctx);
                    }
                    #[cfg(all(
                        any(unix, windows),
                        not(any(target_os = "ios", target_os = "android"))
                    ))]
                    ServiceWork::Edit(key, reply_tx) => {
                        let _ = reply_tx.send(terminals.update(&key, &registry, &mut ctx));
                    }
                    ServiceWork::Shutdown => break,
                }
            }
        });
        Self {
            sessions,
            sender: Some(sender),
            thread: Some(thread),
            client_status,
            last_view,
            client_queue,
            platform_queue,
            transcript,
            frame_host,
        }
    }

    /// Enables [`InspectSnapshot`] publishing on the attached [`Sessions`], if one is present.
    pub fn enable_inspect(&self) {
        if let Some(s) = self.sessions.get() {
            s.enable_inspect();
        }
    }

    /// Records the latest [`PlayerView`] drawn by the client (for `diff`).
    pub fn set_last_view(&self, view: PlayerView) {
        *self
            .last_view
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(view);
    }

    /// Returns a cloneable [`ConsoleHandle`] for submitting commands from other threads.
    #[must_use]
    pub fn handle(&self) -> Option<ConsoleHandle> {
        self.sender.as_ref().map(|sender| ConsoleHandle {
            sessions: self.sessions.clone(),
            sender: sender.clone(),
        })
    }

    /// Submits `line` to the service thread without blocking and returns a channel for the reply.
    #[must_use]
    pub fn submit(&self, line: impl Into<String>) -> Receiver<Reply> {
        self.enable_inspect();
        let (tx, rx) = channel();
        if let Some(sender) = &self.sender {
            let _ = sender.send(ServiceWork::Line(line.into(), tx));
        }
        rx
    }

    /// Runs `line` on the service thread and waits for its [`Reply`].
    #[must_use]
    pub fn run(&self, line: &str) -> Reply {
        self.submit(line.to_owned())
            .recv()
            .unwrap_or_else(|_| Reply::err("console service thread stopped"))
    }

    /// Computes grammar and game-state completions for `line` at byte offset `cursor`.
    #[must_use]
    pub fn complete(&self, line: &str, cursor: usize) -> Completions {
        self.enable_inspect();
        let (tx, rx) = channel();
        if let Some(sender) = &self.sender {
            let _ = sender.send(ServiceWork::Complete(line.to_owned(), cursor, tx));
        }
        rx.recv().unwrap_or_else(|_| Completions::empty(cursor))
    }

    /// Runs `f` on the console service thread and waits for it to finish (used by tests to
    /// arm thread-local test faults on the service thread).
    pub fn on_service_thread(&self, f: impl FnOnce() + Send + 'static) {
        let (tx, rx) = channel();
        if let Some(sender) = &self.sender {
            let _ = sender.send(ServiceWork::WithGame(Box::new(move |_| {
                f();
                let _ = tx.send(());
            })));
            let _ = rx.recv();
        }
    }

    /// Runs `f` against the live game (or offline save) on the service thread, subject to the
    /// service's game-pause timeout.
    ///
    /// # Errors
    ///
    /// Returns a console [`Reply`] if the service stopped, timed out, or had no game/save.
    pub fn with_game_or_save<R: Send + 'static>(
        &self,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, Reply> {
        let (tx, rx) = channel();
        let Some(sender) = &self.sender else {
            return Err(Reply::err("console service thread stopped"));
        };
        sender
            .send(ServiceWork::WithGame(Box::new(move |ctx| {
                let _ = tx.send(ctx.with_game_or_save(f));
            })))
            .map_err(|_| Reply::err("console service thread stopped"))?;
        rx.recv()
            .unwrap_or_else(|_| Err(Reply::err("console service thread stopped")))
    }

    /// Updates the current screen name reported by `status`.
    pub fn set_screen(&self, screen: impl Into<String>) {
        self.client_status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .screen = screen.into();
    }

    /// Updates the recovery reason reported by `status`.
    pub fn set_recovery_reason(&self, reason: Option<String>) {
        self.client_status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recovery_reason = reason;
    }

    /// Returns the current recovery reason, if in recovery mode.
    #[must_use]
    pub fn recovery_reason(&self) -> Option<String> {
        self.client_status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .recovery_reason
            .clone()
    }

    /// Marks the frame thread as attached so `Client` commands are queued to it.
    pub fn attach_frame_thread(&self) {
        self.attach_host(0);
    }

    /// Zero identifies a frame thread without desktop library services.
    pub(crate) fn attach_host(&self, host_interface: u32) {
        *self
            .frame_host
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(host_interface);
    }

    /// Pops the next queued `Client` command for the frame thread to handle, if any.
    #[must_use]
    pub fn poll_client_command(&self) -> Option<ClientCommand> {
        self.client_queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }

    /// Pops the next queued platform request for the host to handle, if any.
    #[must_use]
    pub fn poll_platform_request(&self) -> Option<app_client::command::Request> {
        self.platform_queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front()
    }

    /// Returns the accumulated console transcript (up to 500 lines) as plain text.
    #[must_use]
    pub fn transcript_text(&self) -> String {
        offline::read_transcript(&self.transcript)
    }

    /// Stops the console service thread and waits for it to exit.
    pub fn close(self) {
        drop(self);
    }
}

impl Drop for ConsoleService {
    fn drop(&mut self) {
        *self
            .frame_host
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        if let Some(sender) = self.sender.take() {
            let _ = sender.send(ServiceWork::Shutdown);
        }
        // Wake any client command waiting on the frame thread before joining.
        self.client_queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clear();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Builds the default registry with all implemented runners wired in.
#[must_use]
pub fn build_registry() -> Registry<ConsoleContext> {
    let mut registry = Registry::with_defaults(cfg!(feature = "tools"));
    commands::register(&mut registry);
    registry
}

fn execute_line(
    registry: &Registry<ConsoleContext>,
    line: &str,
    last_command: &mut Option<String>,
    ctx: &mut ConsoleContext,
) -> Reply {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Reply::ok(Vec::new());
    }
    let commands = match parse_line(registry, trimmed, last_command.as_deref()) {
        Ok(cmds) => cmds,
        Err(err) => return Reply::err(format!("error: {err}")),
    };
    if !trimmed.starts_with("!!") {
        *last_command = Some(trimmed.to_owned());
    }
    let mut lines = Vec::new();
    for cmd in commands {
        let scope = registry.get(cmd.name).map(|spec| spec.scope);
        let reply = if scope == Some(Scope::Client) {
            ctx.dispatch_client(cmd)
        } else {
            registry.dispatch(&cmd, ctx)
        };
        lines.extend(reply.lines);
        if !reply.ok {
            return Reply { ok: false, lines };
        }
    }
    Reply { ok: true, lines }
}

fn complete_line(
    registry: &Registry<ConsoleContext>,
    line: &str,
    cursor: usize,
    ctx: &mut ConsoleContext,
) -> Completions {
    let completion_ctx = completion_context(ctx);
    let cursor = clamp_char_boundary(line, cursor);
    Completer::new(registry).complete(line, cursor, &completion_ctx)
}
