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
#[cfg(not(feature = "tools"))]
mod no_playground;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use app_client::command::{Reply, SessionCommand, SessionError};
use app_client::{Failure, Input};
use vellum_host::{Class, Handle, Inbox, spawn_named};
use vellum_protocol::AgentView;
use vellum_session::ai::AgentMove;
use vellum_session::bugs::PlaygroundExample;
use vellum_session::{GameUpdate, Prepared, SessionId, Sessions, StartGame};
use vellum_shell::Dirs;

use crate::bugs::Job;
use crate::cards::CardFeed;
#[cfg(feature = "tools")]
use crate::playground;
pub use decklist::decklist_records;
#[cfg(not(feature = "tools"))]
use no_playground as playground;

/// Handle to the session thread's current [`Sessions`], updated whenever the session thread
/// builds or rebuilds its [`Live`] session.
#[derive(Clone, Default)]
pub struct SharedSessions(Arc<Mutex<Option<Arc<Sessions>>>>);

impl SharedSessions {
    /// Creates a handle pre-populated with `sessions`.
    #[must_use]
    pub fn new(sessions: Arc<Sessions>) -> Self {
        Self(Arc::new(Mutex::new(Some(sessions))))
    }

    /// Returns a clone of the current [`Sessions`] handle, if any.
    #[must_use]
    pub fn get(&self) -> Option<Arc<Sessions>> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn set(&self, sessions: Option<Arc<Sessions>>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = sessions;
    }
}

/// What answers the frame thread's commands: `Sessions`, or a test's stand-in.
pub trait Session {
    /// Called once on the session thread before the first command: starts or resumes a game.
    fn begin(&mut self) {}

    /// The underlying [`Sessions`], if this session wraps one (for the console service).
    fn sessions(&self) -> Option<Arc<Sessions>> {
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
            let _ = sender.send(Work::Command(command));
        }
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
    let thread = spawn_named(THREAD, move || {
        vellum_host::set_class(class);
        guard::run(make, commands, &inbox, &shared);
    });
    Commands {
        sender: Some(sender),
        thread: Some(thread),
        sessions,
        startup_sent: false,
    }
}

/// What the session thread is sent.
enum Work {
    Command(SessionCommand),
    StartScreenReady,
    Bug(Box<Job>),
}

/// The real session. Its views go to the host's inbox as they are emitted.
pub struct Live {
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
    /// The card records last given to the client, which a playground example's views add to.
    cards: CardFeed,
    /// Whether the game in progress is a card's playground example, whose views give the
    /// client the records of the cards they show: a prepared game has no decklist to give them
    /// from.
    by_view: Arc<AtomicBool>,
    /// The playground example played now and the session it was started in, which a bug
    /// report saved during its game names.
    playground: Option<(SessionId, PlaygroundExample)>,
    /// The game joined as a guest, which takes the commands while it lasts.
    pub(crate) joining: crate::multiplayer::Joining,
}

impl Live {
    /// Sessions that keep their replays and ledger in the data folder of `dirs`, the web app's,
    /// or keep none without it, and send every view to `inbox`.
    #[must_use]
    pub fn new(dirs: Option<Dirs>, inbox: Inbox) -> Self {
        Self::showing(dirs, inbox, Some)
    }

    /// As `new`, with each view of a game passed through `shown` before it is sent, which
    /// gives the view to send or None to send nothing.
    pub(crate) fn showing(
        dirs: Option<Dirs>,
        inbox: Inbox,
        shown: impl Fn(GameUpdate) -> Option<GameUpdate> + Send + Sync + 'static,
    ) -> Self {
        let calibration = dirs.is_some().then(calibration::Startup::default);
        let views = inbox.clone();
        let cards = CardFeed::new(inbox.clone());
        let by_view = Arc::new(AtomicBool::new(false));
        let (view_cards, named) = (cards.clone(), Arc::clone(&by_view));
        let emit = move |update: GameUpdate| {
            let Some(update) = shown(update) else {
                return;
            };
            if named.load(Ordering::Relaxed) {
                view_cards.view(&update.view);
            }
            views.send(Input::Update(Box::new(update)));
        };
        let (stops, moves, started) = (inbox.clone(), inbox.clone(), inbox.clone());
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
            moves.send(Input::AiMove {
                session,
                think_ms: m.ms,
                wall_ms: m.wall_ms,
            });
        })
        // Telemetry uses the replay's file stem as the game id and skips `match_started` for
        // resumed games.
        .with_started(move |session, replay, resumed| {
            if let Some(dir) = &started_dir {
                let _ = vellum_update::RecoveryMarker::delete(dir);
                vellum_update::set_game_in_progress(dir, true);
            }
            let game = replay
                .and_then(|path| path.file_stem())
                .and_then(|stem| stem.to_str())
                .map(str::to_owned);
            started.send(Input::GameStarted {
                session,
                game,
                resumed,
            });
        });
        Self {
            sessions: Arc::new(sessions),
            inbox,
            calibration,
            played_by: None,
            resume: None,
            quit_marker,
            data_dir,
            recovery_mode: false,
            offered: Vec::new(),
            cards,
            by_view,
            playground: None,
            joining: crate::multiplayer::Joining::default(),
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
    fn forget_quit(&self) {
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

    /// The same sessions, which start a fresh game of `deck` (default `options::DECK`) against
    /// `opponent` (default `options::OPPONENT`), with the agent `name` answering the person's
    /// decisions in their place: for a phone's unattended runs, which measure drawing while
    /// the AI searches. The seed is `seed`, or the clock's when `None`, as `Sessions::start`
    /// deals one.
    ///
    /// # Errors
    ///
    /// When `deck` is not a known key, naming the valid keys.
    pub fn with_stand_in(
        self,
        name: &str,
        deck: Option<&str>,
        opponent: Option<&str>,
        seed: Option<u64>,
    ) -> Result<Self, String> {
        let seed = seed.unwrap_or_else(clock_seed);
        self.played_by(
            name,
            opponent.unwrap_or(crate::options::OPPONENT),
            deck.unwrap_or(crate::options::DECK),
            seed,
        )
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
    /// from those it was last given records for. The game's first views may reach the client
    /// before the records do; its cards then show their faces once the host has prepared them.
    fn give_cards(&mut self) {
        self.by_view.store(false, Ordering::Relaxed);
        self.playground = None;
        let Some(replay) = self.sessions.current_replay() else {
            return;
        };
        // A sideboard card can enter the game (a wish's pick, a companion), so it needs a
        // record as a main deck card does.
        let printings = vellum_session::printings::printings_of(&replay.decks);
        let lists: Vec<_> = replay.decks.into_iter().chain(replay.sideboards).collect();
        let records = || {
            let mut records = decklist_records(&lists);
            vellum_session::card_records::add_printings(&mut records, printings);
            records
        };
        self.cards.decks(lists.clone(), records);
    }

    /// Starts the card's playground variant in place of the game in progress (`start_prepared`).
    fn start_playground(&mut self, card: String, variant: String) -> Result<SessionId, String> {
        let session = self.start_prepared(playground::prepared(&card, &variant)?)?;
        self.playground = Some((session, PlaygroundExample { card, variant }));
        Ok(session)
    }

    /// Starts `prepared` in place of the game in progress, its views giving the client the
    /// records of the cards they show: a prepared game has no decklist to give them from.
    pub(crate) fn start_prepared(&mut self, prepared: Prepared) -> Result<SessionId, String> {
        self.by_view.store(true, Ordering::Relaxed);
        (self.sessions.start_prepared(prepared)).map_err(|error| error.to_string())
    }
}

/// One search of the opponent's: how long its decision took in milliseconds, search and all,
/// as the game timed it, and the rollouts and engine steps it spent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Searched {
    pub ms: u64,
    pub rollouts: u64,
    pub work: u64,
}

impl Searched {
    /// The search behind `decision`, or `None` when it made its answer without one.
    #[must_use]
    pub fn of(decision: &AgentMove) -> Option<Self> {
        let search = decision.search.as_ref()?;
        Some(Self {
            ms: decision.ms,
            rollouts: u64::from(search.rollouts),
            work: search.work,
        })
    }
}

/// What `searches` did, one line: how many there were, the rollouts and engine steps they
/// spent, and both a second of thinking. `None` when they took no time.
#[must_use]
pub fn search_report(searches: &[Searched]) -> Option<String> {
    let ms: u64 = searches.iter().map(|s| s.ms).sum();
    if ms == 0 {
        return None;
    }
    let rollouts: u64 = searches.iter().map(|s| s.rollouts).sum();
    let work: u64 = searches.iter().map(|s| s.work).sum();
    let seconds = ms as f64 / 1e3;
    Some(format!(
        "vellum: search: {} decisions searched in {seconds:.1} s, {rollouts} rollouts and \
         {work} engine steps: {:.0} rollouts/s, {:.0} engine steps/s",
        searches.len(),
        rollouts as f64 / seconds,
        work as f64 / seconds,
    ))
}

impl Session for Live {
    fn sessions(&self) -> Option<Arc<Sessions>> {
        Some(Arc::clone(&self.sessions))
    }

    fn recovery_data_dir(&self) -> Option<&std::path::Path> {
        self.data_dir.as_deref()
    }

    /// Starts the game `played_by` asked for, or resumes the replay file `resuming` named.
    /// Otherwise, after the player quit on purpose (`Dirs::quit_marker`), it only looks for the
    /// newest unfinished game and tells the client it can be continued (`Input::SavedGame`);
    /// after any other end of the app, such as a crash or a phone's app being stopped, it
    /// resumes that game. Then it sends the agents a person may play, which put the client on
    /// the start screen when no game has sent a view.
    fn begin(&mut self) {
        let mut moved_aside = false;
        let mut resumed = false;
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
                self.inbox.send(Input::SavedGame);
            }
        } else {
            let restored = vellum_shell::resume_latest(&self.sessions);
            moved_aside = restored.moved_aside > 0;
            resumed = restored.session.is_some();
        }
        self.give_cards();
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
        if let Some(reply) = self.joining.run(&self.inbox, &command) {
            return reply;
        }
        self.cancel_calibration_for(&command);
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
            SessionCommand::Click(request) => Reply::Click(sessions.click(request)),
            SessionCommand::Start(request) => {
                let started = sessions.start(&request).map(|_| ());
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
            SessionCommand::Shortcut(request) => decided(
                request.decision,
                sessions.shortcut(request.decision, request.offer, request.count),
            ),
            SessionCommand::RespondShortcut(request) => {
                Reply::Done(sessions.respond_shortcut(request))
            }
            SessionCommand::CancelProposal(request) => {
                Reply::Done(sessions.cancel_proposal(request))
            }
            SessionCommand::PassOn(decision) => Reply::Done(sessions.pass_on(decision)),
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
            SessionCommand::Join(_) => unreachable!("joining answers it"),
            // The host session is built by the tickets that follow the Multiplayer page. Until
            // it lands, the page's buttons only log.
            SessionCommand::OpenRoom(_)
            | SessionCommand::Rejoin { .. }
            | SessionCommand::ResumeRoom => {
                eprintln!("vellum: hosting is not built yet");
                Reply::Done(Ok(()))
            }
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
        self.joining.end();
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
