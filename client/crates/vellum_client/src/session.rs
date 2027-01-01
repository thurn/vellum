//! The session thread (docs/vellum-3d.md, "Threads"). The frame thread never calls a function of
//! `Sessions`, because one can wait on a lock: it sends each `SessionCommand` down a channel,
//! and this thread calls the function the command names and hands the result back to the host
//! as an `Input::Reply`, which wakes the event loop. A bug report goes down the same channel,
//! so that it is written after every command sent before it, and its result comes back as an
//! `Input::BugSaved`.
//!
//! When a game starts or resumes, the thread gives the client the card store's records for both
//! decklists, both sideboards and the tokens their cards make (`Input::Cards`), from which the
//! client lists the match's faces for the host's asset workers to prepare (docs/vellum-3d.md,
//! "Preparation").
//!
//! The thread puts itself in the default scheduling class before it starts or resumes a game.
//! The game's thread and the search threads are started from it and inherit that class, so the
//! AI runs below drawing and the asset workers (decision C9) with no hook in the session or the
//! search, and as fast as the web app's session, which runs in the same class.
//! `--search-class` puts it in another class, to compare them.
//!
//! If `Session::begin`, `Session::run` or `Session::save_bug` panics, the session thread catches
//! the panic, writes it to the journal, sends `Input::Failure(Failure::GameStopped)` to the
//! client, drops the broken session and rebuilds it on the same thread without calling `begin`.
//! A session rebuilt this way starts with no game; the notice's Resume button then asks it to
//! resume the newest unfinished game from its save.

mod calibration;
mod decklist;
mod guard;
mod modes;
#[cfg(not(feature = "tools"))]
mod no_playground;
mod searched;
mod setup;
mod shared;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};

use app_client::command::{Reply, SessionCommand, SessionError};
use app_client::{Failure, Input};
use vellum_host::{Class, Handle, Inbox, spawn_named};
use vellum_protocol::AgentView;
use vellum_session::bugs::PlaygroundExample;
use vellum_session::{GameUpdate, SessionId, Sessions, StartGame};
use vellum_shell::Dirs;

use crate::bugs::Job;
use crate::cards::CardFeed;
use crate::multiplayer::JoinedWatch;
#[cfg(feature = "tools")]
use crate::playground;
pub use decklist::{attraction_lists, decklist_records};
pub use modes::{ModeFactory, Selection};
#[cfg(not(feature = "tools"))]
use no_playground as playground;
pub use searched::{Searched, search_report};
pub use setup::{Calibration, PlayedBy, Setup};
pub use shared::SharedSessions;

/// What answers the frame thread's commands: `Sessions`, or a test's stand-in.
pub trait Session {
    /// Called once on the session thread before the first command: starts or resumes a game.
    fn begin(&mut self) {}

    /// The underlying [`Sessions`], if this session wraps one (for the console service).
    fn sessions(&self) -> Option<Arc<Sessions>> {
        None
    }

    /// Shows whether this session is joined to another player's game (for the console
    /// service), if it can join one.
    fn joined(&self) -> Option<JoinedWatch> {
        None
    }

    /// The current game identifier (replay path or session id) and decision index, used by the
    /// session guard to detect a second panic at the same decision index in the same game.
    fn panic_point(&self) -> Option<(String, usize)> {
        self.sessions().and_then(|sessions| {
            let status = sessions.status();
            let game = status
                .replay
                .as_ref()
                .map(|path| path.display().to_string())
                .or_else(|| status.session.map(|id| format!("session:{}", id.0)))?;
            Some((game, status.decisions))
        })
    }

    /// Data folder where `recovery.json` is written on repeated panics, if this session writes
    /// to disk.
    fn recovery_data_dir(&self) -> Option<&std::path::Path> {
        None
    }

    /// The start screen was drawn and the host's startup asset work finished.
    fn start_screen_ready(&mut self) {}

    /// Calls the function of the session that `command` names, and returns its result.
    fn run(&mut self, command: SessionCommand) -> Reply;

    /// Writes a bug report, with what the session knows of the game.
    ///
    /// # Errors
    ///
    /// When the report cannot be written, with the reason the client shows.
    fn save_bug(&mut self, job: Job) -> Result<(), String> {
        job.write(None)
    }

    /// Called once on the session thread after the last command, when the frame thread has
    /// closed its end.
    fn end(&mut self) {}
}

/// The frame thread's end of the session thread: where commands go. Dropping it ends the
/// session thread once it has run every command sent so far, and waits briefly for it.
pub struct Commands {
    sender: Option<Sender<Work>>,
    thread: Option<Handle<()>>,
    sessions: SharedSessions,
    startup_sent: bool,
    /// The commands sent whose replies are not yet in the inbox.
    awaiting: Arc<AtomicUsize>,
}

impl Commands {
    /// Handle to the session thread's [`Sessions`], for the console service.
    #[must_use]
    pub fn sessions(&self) -> SharedSessions {
        self.sessions.clone()
    }
    /// Sends `command` to the session thread and returns at once.
    pub fn send(&self, command: SessionCommand) {
        // The thread ends only when this handle is dropped, so a failed send means it
        // panicked, and the panic has already been printed.
        if let Some(sender) = &self.sender {
            self.awaiting.fetch_add(1, Ordering::SeqCst);
            let _ = sender.send(Work::Command(Box::new(command)));
        }
    }

    /// Whether a command sent has not yet had its reply sent to the inbox.
    #[must_use]
    pub fn awaiting_reply(&self) -> bool {
        self.awaiting.load(Ordering::SeqCst) > 0
    }

    /// Tells the session once that the start screen is ready.
    pub fn start_screen_ready(&mut self) {
        if !std::mem::replace(&mut self.startup_sent, true)
            && let Some(sender) = &self.sender
        {
            let _ = sender.send(Work::StartScreenReady);
        }
    }

    /// Sends a bug report to be written on the session thread and returns at once.
    pub fn save_bug(&self, job: Job) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(Work::Bug(Box::new(job)));
        }
    }

    /// Ends the session thread once it has run every command sent so far, and waits briefly.
    pub fn close(self) {
        drop(self);
    }

    /// Closes the command channel and waits at most `wait` for the session thread.
    pub fn close_within(mut self, wait: Duration) {
        self.finish_within(wait);
    }

    /// Closes the command channel and joins the session before the host replaces the client.
    pub(crate) fn close_and_join(mut self) {
        drop(self.sender.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    fn finish_within(&mut self, wait: Duration) {
        drop(self.sender.take());
        let Some(thread) = self.thread.take() else {
            return;
        };
        let start = Instant::now();
        while !thread.is_finished() {
            let remaining = wait.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                vellum_session::journal::warn(
                    "session",
                    "session thread did not finish while closing",
                    serde_json::json!({ "wait_ms": wait.as_millis() }),
                );
                return;
            }
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        }
        let _ = thread.join();
    }
}

const CLOSE_WAIT: Duration = Duration::from_secs(2);

impl Drop for Commands {
    fn drop(&mut self) {
        self.finish_within(CLOSE_WAIT);
    }
}

/// The name of the session thread.
pub const THREAD: &str = "session";

/// Starts the session thread in `class`: `make` builds the session there, which `begin`s,
/// runs each command sent, sending each reply to `inbox`, and `end`s when `Commands` is
/// dropped. If `begin`, `run` or `save_bug` panics, the thread journals the panic, tells the
/// client `Failure::GameStopped`, drops the broken session and calls `make` again without
/// calling `begin`.
///
/// # Panics
///
/// When the system cannot start a thread.
pub fn spawn<S: Session>(
    class: Class,
    make: impl FnMut() -> S + Send + 'static,
    inbox: Inbox,
) -> Commands {
    let (sender, commands) = channel::<Work>();
    let sessions = SharedSessions::default();
    let shared = sessions.clone();
    let awaiting = Arc::new(AtomicUsize::new(0));
    let taken = Arc::clone(&awaiting);
    let thread = spawn_named(THREAD, move || {
        vellum_host::set_class(class);
        guard::run(make, commands, &inbox, &shared, &taken);
    });
    Commands {
        sender: Some(sender),
        thread: Some(thread),
        sessions,
        startup_sent: false,
        awaiting,
    }
}

/// What the session thread is sent.
enum Work {
    Command(Box<SessionCommand>),
    StartScreenReady,
    Bug(Box<Job>),
}

/// The real session. Its views go to the host's inbox as they are emitted.
pub struct Live {
    pub(crate) modes: ModeFactory,
    table: modes::Table,
    sessions: Arc<Sessions>,
    /// The host's inbox, which `begin` sends the agents to.
    inbox: Inbox,
    /// The pending or running startup search, when this launch can calibrate.
    calibration: Option<calibration::Startup>,
    /// The game `begin` starts in place of resuming one (`--agent`), and the agent that answers
    /// for the viewer in it, if any.
    played_by: Option<(StartGame, Option<String>)>,
    /// The replay file `--replay` asked to resume in place of the newest game.
    resume: Option<PathBuf>,
    /// The file that says the player quit the desktop app on purpose (`Dirs::quit_marker`),
    /// when the sessions save their games.
    quit_marker: Option<PathBuf>,
    /// Data folder where `recovery.json` and `game-in-progress` live.
    data_dir: Option<PathBuf>,
    /// Whether this launch started in recovery mode: resumes no game on `begin`.
    recovery_mode: bool,
    /// The agents `--offer` puts before the session's own on the start screen, whose games are
    /// played against the first agent offered.
    offered: Vec<AgentView>,
    /// The card records last given to the client, which hands it every view after the records
    /// of the cards the view names.
    pub(crate) cards: CardFeed,
    /// The playground example played now and the session it was started in, which a bug
    /// report saved during its game names.
    playground: Option<(SessionId, PlaygroundExample)>,
    /// The game joined as a guest, which takes the commands while it lasts.
    pub(crate) joining: crate::multiplayer::Joining,
    /// The room this app hosts, if any.
    pub(crate) hosting: crate::multiplayer::Hosts,
    /// Background lobby discovery over past peers (`peers.json`).
    pub(crate) discovery: crate::multiplayer::discover::Discovery,
}

impl Live {
    /// Sessions that keep their replays and ledger in the data folder of `dirs`, the web app's,
    /// or keep none without it, and send every view to `inbox`.
    #[must_use]
    pub fn new(dirs: Option<Dirs>, inbox: Inbox) -> Self {
        Self::showing(dirs, inbox, ModeFactory::default(), Some)
    }

    /// As `new`, with the game rules of `modes` installed, which a room for anything but a
    /// constructed game needs.
    #[must_use]
    pub fn with_modes(dirs: Option<Dirs>, inbox: Inbox, modes: ModeFactory) -> Self {
        Self::showing(dirs, inbox, modes, Some)
    }

    /// As `new`, with each view of a game passed through `shown` before it is sent, which
    /// gives the view to send or None to send nothing.
    pub(crate) fn showing(
        dirs: Option<Dirs>,
        inbox: Inbox,
        modes: ModeFactory,
        shown: impl Fn(GameUpdate) -> Option<GameUpdate> + Send + Sync + 'static,
    ) -> Self {
        let calibration = dirs.is_some().then(calibration::Startup::default);
        let cards = CardFeed::new(inbox.clone());
        let view_cards = cards.clone();
        let hosting = crate::multiplayer::Hosts::default();
        let watch = hosting.watch();
        let room = hosting.watch();
        let table = modes::Table::default();
        let views = table.clone();
        let starts = table.clone();
        let emit = move |update: GameUpdate| {
            watch.host_view(&update);
            let Some(mut update) = shown(update) else {
                return;
            };
            views.bind(&mut update);
            view_cards.give(update);
        };
        let (stops, decisions, started) = (inbox.clone(), inbox.clone(), cards.clone());
        let quit_marker = dirs.as_ref().map(Dirs::quit_marker);
        let data_dir = dirs.as_ref().map(|d| d.data.clone());
        let stopped_dir = data_dir.clone();
        let started_dir = data_dir.clone();
        let finished_dir = data_dir.clone();
        let sessions = match dirs {
            Some(dirs) => vellum_shell::sessions(&vellum_cards::CARDS, &dirs, emit),
            None => Sessions::new(&vellum_cards::CARDS, None, emit),
        }
        .with_shortcuts(vellum_cards::SHORTCUTS)
        // Clear the in-progress indicator when a game ends normally.
        .with_finished(move |_| {
            if let Some(dir) = &finished_dir {
                vellum_update::set_game_in_progress(dir, false);
            }
        })
        // A game whose thread panicked is forgotten, and the client hears of it.
        .with_stopped(move |session| {
            if let Some(dir) = &stopped_dir {
                vellum_update::set_game_in_progress(dir, false);
            }
            stops.send(Input::GameStopped(session));
        })
        // The app measures the AI's decision times per game (`field::Measures`).
        .with_moves(move |session, m| {
            decisions.send(Input::AiMove {
                session,
                think_ms: m.ms,
                wall_ms: m.wall_ms,
            });
        })
        // Telemetry uses the replay's file stem as the game id and skips `match_started` for
        // resumed games.
        .with_mode_started(move |session, replay, resumed, match_id, mode_id| {
            let restored = resumed.then_some(mode_id).and_then(|id| modes.table(id));
            starts.started(session, match_id, restored);
            room.game_started(session, replay, match_id);
            if let Some(dir) = &started_dir {
                let _ = vellum_update::RecoveryMarker::delete(dir);
                vellum_update::set_game_in_progress(dir, true);
            }
            let game = replay
                .and_then(|path| path.file_stem())
                .and_then(|stem| stem.to_str())
                .map(str::to_owned);
            started.started(session, game, resumed);
        });
        hosting.install(&sessions);
        Self {
            sessions: Arc::new(sessions),
            inbox,
            calibration,
            played_by: None,
            resume: None,
            quit_marker,
            data_dir,
            recovery_mode: false,
            modes,
            table,
            offered: Vec::new(),
            cards,
            playground: None,
            joining: crate::multiplayer::Joining::default(),
            hosting,
            discovery: crate::multiplayer::discover::Discovery::default(),
        }
        .room_clock(std::time::Instant::now)
    }

    /// Use this monotonic clock for the hosted game's sideboard breaks.
    #[must_use]
    pub fn room_clock(self, now: impl Fn() -> std::time::Instant + Send + Sync + 'static) -> Self {
        let watch = self.hosting.watch();
        let sessions = Arc::into_inner(self.sessions)
            .expect("Live builder owns the sole Arc<Sessions>")
            .with_sideboard_clock(move |session| watch.plays(session).then(&now));
        Self {
            sessions: Arc::new(sessions),
            ..self
        }
    }

    /// Marks this session as starting in recovery mode, so `begin` does not auto-resume a game.
    #[must_use]
    pub fn with_recovery_mode(mut self, enabled: bool) -> Self {
        self.recovery_mode = enabled;
        self
    }

    /// Removes the quit marker as a game starts or resumes, so that a crash in that game, or a
    /// library swap after it ends, resumes the newest game again at the next launch.
    pub(crate) fn forget_quit(&self) {
        if let Some(marker) = &self.quit_marker
            && let Err(error) = std::fs::remove_file(marker)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            vellum_session::journal::warn(
                "session",
                "the quit marker could not be removed",
                serde_json::json!({ "marker": marker, "error": error.to_string() }),
            );
        }
    }

    /// The same sessions, which upload each finished game's replay through `replays` when the
    /// game is over and its replay is saved (`Sessions::with_finished`). The telemetry reads
    /// and gzips the file on the game's thread and spools it only while gameplay logs are on.
    #[must_use]
    pub fn uploading(self, replays: Option<vellum_telemetry::Replays>) -> Self {
        let Some(replays) = replays else {
            return self;
        };
        let finished_dir = self.data_dir.clone();
        let sessions = Arc::into_inner(self.sessions)
            .expect("Live builder owns the sole Arc<Sessions>")
            .with_finished(move |path| {
                if let Some(dir) = &finished_dir {
                    vellum_update::set_game_in_progress(dir, false);
                }
                replays.upload(path);
            });
        Self {
            sessions: Arc::new(sessions),
            ..self
        }
    }

    /// The same sessions, whose start screen offers the agents `names` before the session's
    /// own, so that its games are played against the first of them in place of the champion.
    /// A name no agent has is left out.
    #[must_use]
    pub fn offering(mut self, names: &[String]) -> Self {
        self.offered = (names.iter())
            .filter_map(|name| vellum_search::agent(name))
            .map(vellum_session::agent_view)
            .collect();
        self
    }

    /// The same sessions, which resume the game in the replay file at `path` on `begin` in place
    /// of the newest game, saving nothing (`Sessions::resume_replay`).
    #[must_use]
    pub fn resuming(mut self, path: PathBuf) -> Self {
        self.resume = Some(path);
        self
    }

    /// The same sessions, which start a fresh game of `deck` (a key in `vellum_protocol::DECKS`)
    /// between `opponent` and `agent`, which answers for the viewer, dealt from `seed`, instead
    /// of resuming one.
    ///
    /// # Errors
    ///
    /// When `deck` is not a known key, naming the valid keys.
    pub fn played_by(
        mut self,
        agent: &str,
        opponent: &str,
        deck: &str,
        seed: u64,
    ) -> Result<Self, String> {
        let start =
            vellum_session::start_game(deck, opponent, seed).map_err(|error| error.to_string())?;
        self.played_by = Some((start, Some(agent.to_owned())));
        Ok(self)
    }

    /// The same sessions, which start `start` on `begin` with the viewer answering their own
    /// decisions.
    #[must_use]
    pub(crate) fn playing(mut self, start: StartGame) -> Self {
        self.played_by = Some((start, None));
        self
    }

    /// The same sessions, playing each game on the thread that sends the session its commands
    /// (`Sessions::on_calling_thread`) with every agent searching at `budget`.
    #[must_use]
    pub(crate) fn on_calling_thread(self, budget: vellum_search::Budget) -> Self {
        let sessions = Arc::into_inner(self.sessions)
            .expect("Live builder owns the sole Arc<Sessions>")
            .on_calling_thread()
            .with_budget(budget);
        Self {
            sessions: Arc::new(sessions),
            ..self
        }
    }

    /// Configure the AI's opening for an installed session test.
    #[cfg(feature = "tools")]
    #[must_use]
    pub fn with_scripted_opening(self, concedes: fn(u64) -> bool) -> Self {
        let sessions =
            Arc::into_inner(self.sessions).expect("Live builder owns the sole Arc<Sessions>");
        Self {
            sessions: Arc::new(sessions.with_scripted_opening(concedes)),
            ..self
        }
    }

    /// Returns a shared handle to the underlying [`Sessions`].
    #[must_use]
    pub fn sessions(&self) -> Arc<Sessions> {
        Arc::clone(&self.sessions)
    }

    /// Returns a clone of the host inbox this session emits views to.
    #[must_use]
    pub fn inbox(&self) -> Inbox {
        self.inbox.clone()
    }

    /// Where the game in progress stands, when it plays on the calling thread.
    pub(crate) fn progress(&self) -> Option<vellum_session::Progress> {
        self.sessions.progress()
    }
}

/// A seed from the system clock, as `Sessions::start` deals one.
#[must_use]
pub(crate) fn clock_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u64)
}

impl Live {
    /// Gives the client the card records of the game in progress when its decklists differ
    /// from those it was last given records for. A view that reaches the client before them
    /// brings the records of its own cards (`CardFeed::give`).
    pub(crate) fn give_cards(&mut self) {
        self.playground = None;
        let Some(replay) = self.sessions.current_replay() else {
            return;
        };
        // A sideboard card can enter the game (a wish's pick, a companion), so it needs a
        // record as a main deck card does.
        let printings = vellum_session::printings::printings_of(&replay.decks);
        let attractions = decklist::attraction_lists(&replay.supplements);
        let lists: Vec<_> = (replay.decks.into_iter())
            .chain(replay.sideboards)
            .chain(attractions)
            .collect();
        let match_id = replay.match_game.map(|game| game.match_id);
        // Give every match basic up front so a later catalog cannot reveal which one
        // the opponent added privately, and the editor can immediately draw any choice.
        let basics: &[_] = if match_id.is_some() {
            &vellum_protocol::sideboard::MATCH_BASICS
        } else {
            &[]
        };
        let records = || {
            let mut records = decklist::decklist_records_including(&lists, basics);
            vellum_session::card_records::add_printings(&mut records, printings);
            records
        };
        self.cards.decks(match_id, lists.clone(), records);
    }

    /// Starts the card's playground variant in place of the game in progress (`start_prepared`).
    fn start_playground(&mut self, card: String, variant: String) -> Result<SessionId, String> {
        let prepared = playground::prepared(&card, &variant)?;
        let session = self.start_prepared(|sessions| sessions.start_prepared(prepared))?;
        self.playground = Some((session, PlaygroundExample { card, variant }));
        Ok(session)
    }

    /// Has `start` start a prepared game in place of the game in progress, its views giving the client the
    /// records of the cards they show: a prepared game has no decklist to give them from.
    pub(crate) fn start_prepared(
        &mut self,
        start: impl FnOnce(&Sessions) -> Result<SessionId, vellum_session::SessionError>,
    ) -> Result<SessionId, String> {
        // The game's face list starts again from its views, not from the last decklists.
        self.cards.forget();
        start(&self.sessions).map_err(|error| error.to_string())
    }
}

impl Session for Live {
    fn sessions(&self) -> Option<Arc<Sessions>> {
        Some(Arc::clone(&self.sessions))
    }

    fn recovery_data_dir(&self) -> Option<&std::path::Path> {
        self.data_dir.as_deref()
    }

    fn joined(&self) -> Option<JoinedWatch> {
        Some(self.joining.watch())
    }

    /// Starts the game `played_by` asked for, or resumes the replay file `resuming` named.
    /// Otherwise, after the player quit on purpose (`Dirs::quit_marker`), it only looks for the
    /// newest unfinished game; after any other end of the app, such as a crash or a phone's app
    /// being stopped, it resumes that game. It tells the client what Continue goes back to
    /// (`Input::SavedGame`): the newest of that unfinished single-player game, the hosted room
    /// and the joined game (`multiplayer::continuable`). Then it sends the agents a person may play, which put the client on
    /// the start screen when no game has sent a view.
    fn begin(&mut self) {
        let mut moved_aside = false;
        let mut resumed = false;
        let mut solo = None;
        self.inbox
            .send(Input::Supplements(Arc::new(self.modes.supplements())));
        if self.recovery_mode {
            // Even find_latest replays the save and may move it aside. Leave it untouched
            // until the player asks the console to inspect or resume it.
            self.give_cards();
            self.inbox.send(Input::Agents(vellum_session::agents()));
            return;
        }
        if let Some((start, agent)) = &self.played_by {
            if let Err(error) = self.sessions.start_game(start, agent.as_deref()) {
                eprintln!("vellum: the game did not start: {error:?}");
            }
        } else if let Some(path) = &self.resume {
            if let Err(error) = self.sessions.resume_replay(path) {
                eprintln!("vellum: {} does not resume: {error}", path.display());
            }
        } else if self
            .quit_marker
            .as_ref()
            .is_some_and(|marker| marker.exists())
        {
            let found = self.sessions.find_latest();
            moved_aside = found.moved_aside > 0;
            if found.unfinished {
                solo = self
                    .data_dir
                    .as_deref()
                    .map_or_else(|| Some(String::new()), crate::multiplayer::solo_save);
            }
        } else if self.resumes_room() {
            // The newest game is the hosted room's: it resumes with its room open, never as a
            // single-player game.
            match self.resume_room() {
                Ok(()) => resumed = true,
                Err(error) => eprintln!("vellum: the hosted game does not resume: {error:?}"),
            }
        } else {
            let restored = vellum_shell::resume_latest(&self.sessions);
            moved_aside = restored.moved_aside > 0;
            resumed = restored.session.is_some();
        }
        self.give_cards();
        if let Some(continuable) = crate::multiplayer::continuable(self.data_dir.as_deref(), solo) {
            self.inbox.send(Input::SavedGame(continuable));
        }
        crate::multiplayer::Hosts::offer(&self.inbox, self.data_dir.as_deref());
        let mut agents = self.offered.clone();
        agents.extend(vellum_session::agents());
        self.inbox.send(Input::Agents(agents));
        if moved_aside {
            self.inbox.send(Input::Failure(Failure::SaveNotRestored));
        }
        if resumed || self.played_by.is_some() || self.resume.is_some() {
            self.calibration = None;
        }
    }

    fn start_screen_ready(&mut self) {
        if let Some(calibration) = &mut self.calibration {
            calibration.start(&self.inbox);
        }
    }

    fn run(&mut self, command: SessionCommand) -> Reply {
        if let Some(reply) = self.run_multiplayer(&command) {
            return reply;
        }
        self.cancel_calibration_for(&command);
        if command == SessionCommand::Resume && self.resumes_room() {
            return Reply::Done(self.resume_room());
        }
        if matches!(
            command,
            SessionCommand::Start(_)
                | SessionCommand::Resume
                | SessionCommand::PlaygroundStart { .. }
        ) {
            self.forget_quit();
        }
        let sessions = &self.sessions;
        match command {
            SessionCommand::SubmitSideboard(request) => {
                let reply = sessions.submit_sideboard(&request);
                if reply.is_ok() {
                    self.give_cards();
                }
                Reply::Sideboard(reply)
            }
            SessionCommand::Click(request) => Reply::Click(sessions.click(request)),
            SessionCommand::Start(request) => {
                let started = self.start_game(&request);
                self.give_cards();
                Reply::Started(started)
            }
            SessionCommand::Resume => {
                let moved_aside = vellum_shell::resume_latest(sessions).moved_aside > 0;
                self.give_cards();
                if moved_aside {
                    self.inbox.send(Input::Failure(Failure::SaveNotRestored));
                }
                Reply::Done(Ok(()))
            }
            SessionCommand::Choose(request) => {
                decided(request.decision, sessions.choose_request(request))
            }
            SessionCommand::Cancel(decision) => decided(decision, sessions.cancel(decision)),
            SessionCommand::Undo(decision) => decided(decision, sessions.undo(decision)),
            SessionCommand::Shortcut(request) => {
                decided(request.decision, sessions.propose(request.clone()))
            }
            SessionCommand::RespondShortcut(request) => {
                Reply::Done(sessions.respond_shortcut(request))
            }
            SessionCommand::CancelProposal(request) => {
                Reply::Done(sessions.cancel_proposal(request))
            }
            SessionCommand::PassOn(decision) => Reply::Done(sessions.pass_on(decision)),
            SessionCommand::Delegate(decision) => Reply::DecisionAction {
                decision,
                result: sessions.delegate(decision),
            },
            SessionCommand::SetStops(session, stops) => {
                Reply::Done(sessions.set_stops(session, stops))
            }
            SessionCommand::Concede(session) => Reply::Done(sessions.concede(session)),
            SessionCommand::PlaygroundFind(text) => {
                Reply::PlaygroundFound(text.clone(), playground::find(&text))
            }
            SessionCommand::PlaygroundExamples(card) => {
                Reply::PlaygroundExamples(playground::examples(&card))
            }
            SessionCommand::PlaygroundStart { card, variant } => {
                Reply::PlaygroundStarted(self.start_playground(card, variant))
            }
            SessionCommand::Join { .. }
            | SessionCommand::Rejoin { .. }
            | SessionCommand::CancelJoin
            | SessionCommand::WatchLobbies(_) => {
                unreachable!("joining or discovery answers it")
            }
            SessionCommand::OpenRoom(_)
            | SessionCommand::ResumeRoom
            | SessionCommand::SeatAgent { .. }
            | SessionCommand::AddSeat { .. }
            | SessionCommand::RemoveSeat(_)
            | SessionCommand::StartRoom
            | SessionCommand::PlayAgain
            | SessionCommand::LetAgentPlay(_)
            | SessionCommand::ReopenSeat(_) => unreachable!("hosting answers it"),
            // A guest picks a deck, renames itself, says it is ready or leaves, and `joining`
            // answered these while this app was joined to a game. A host with a room picks
            // its deck or renames itself, and `host` answered those.
            SessionCommand::PickDeck(_)
            | SessionCommand::PickSupplement(_)
            | SessionCommand::Rename(_)
            | SessionCommand::Ready(_)
            | SessionCommand::LeaveRoom => Reply::Done(Err(SessionError::Disconnected)),
        }
    }

    fn save_bug(&mut self, job: Job) -> Result<(), String> {
        let latest = job.latest_session();
        let job = match &self.playground {
            Some((session, example)) if latest == Some(*session) => {
                job.in_playground(example.clone())
            }
            _ => job,
        };
        job.write(Some(&self.sessions))
    }

    /// With `--agent`, prints what the opponent's searches did (`search_report`), over the
    /// latest of its decisions the session keeps (200).
    /// Stops every game and waits for its thread, and waits for the
    /// bug reports being filed: the session thread ends only once no game or report it started
    /// still runs. A conceded game still saves its result first.
    fn end(&mut self) {
        self.discovery.end();
        self.joining.end();
        self.hosting.end();
        self.calibration = None;
        self.sessions.close();
        // Only locally built desktop apps with `developer-filing` have a local filing queue.
        #[cfg(all(
            feature = "developer-filing",
            not(any(target_os = "ios", target_os = "android"))
        ))]
        vellum_session::bugs::filing::wait();
        if !matches!(self.played_by, Some((_, Some(_)))) {
            return;
        }
        let searches: Vec<Searched> = self
            .sessions
            .agent_moves()
            .iter()
            .filter_map(Searched::of)
            .collect();
        let report = search_report(&searches);
        println!(
            "{}",
            report.unwrap_or_else(|| "vellum: search: nothing was searched".to_owned())
        );
    }
}

/// The reply to a command on the open decision `decision`, which the client may retry.
fn decided(decision: vellum_protocol::DecisionId, result: Result<(), SessionError>) -> Reply {
    Reply::DecisionAction { decision, result }
}
