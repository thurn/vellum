//! `GameSession`: a [`Game`] on its own thread (architecture §19.2), so agents think without
//! blocking IPC. The human's answers arrive by [`GameSession::choose`]; views leave through
//! the callback the session was started with.
//!
//! A test that needs a game to be a function of its seed and its inputs plays it on the
//! calling thread instead ([`crate::Sessions::on_calling_thread`]): each command plays the game
//! on to the human's next decision before it returns, through the same code the thread runs.

mod commands;
mod publish;

use std::any::Any;
use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::thread::{self, ThreadId};
use std::time::Duration;

use serde_json::json;
use vellum_search::Budget;
use vellum_threads::{Handle, spawn_named};

use crate::game::{Answer, Game, OpenDecision};
use crate::ledger::Ledger;
use crate::prompt::{ClickReply, ClickRequest};
use crate::protocol::{PlayerView, SessionId, StopsSetting};
use crate::sessions::inspect::RecentEvents;
use crate::sessions::{LatestReplay, PauseError, PauseGuard, StatusTracker, ThreadState};
use crate::writer::ReplayWriter;
use crate::{SessionError, fault, journal};
use publish::{click, ends, publish_view, refused, take_concession};
use vellum_engine::Seat;

/// A game against an agent, running on its own thread or on the caller's. Dropping it detaches
/// the view stream and stops play at the next decision, where any pending concession is taken.
pub(crate) struct GameSession {
    driver: Driver,
    /// The human's open decision, as the game last emitted it; none once it is answered.
    open: Arc<Mutex<Option<OpenDecision>>>,
    /// The game's stop flag ([`Game::stop_flag`]).
    stop: Arc<AtomicBool>,
    detached: Arc<AtomicBool>,
    /// The seats whose humans requested a concession, one bit each by seat index, which the
    /// game takes at the next decision even while it plays on without them.
    conceded: Arc<AtomicU32>,
    /// The hand-overs and take-backs requested and not yet made ([`Handing`]).
    handing: Handing,
    /// The seats humans play ([`crate::StartGame::humans`]).
    humans: Vec<Seat>,
    /// The local human's seat ([`crate::StartGame::humans`]), for whom the commands without a
    /// seat act: the first seat in a game with no human.
    local: Seat,
    /// The game's thread, if it plays on one.
    thread: Option<Handle<()>>,
    thread_id: Arc<OnceLock<ThreadId>>,
    /// The writer of the game's replay file, if it has one, which dropping the session flushes.
    writer: Option<ReplayWriter>,
    /// Where the writer writes the game's replay file, if anywhere.
    path: Option<PathBuf>,
}

/// The thread of a game that no longer has a screen ([`GameSession::retire`]), which may still
/// be saving a conceded game's result, and its stop flag, so that a closing session can stop
/// and join it.
pub(crate) struct Retired {
    stop: Arc<AtomicBool>,
    thread: Handle<()>,
    thread_id: Arc<OnceLock<ThreadId>>,
}

impl Retired {
    /// Whether the thread has ended.
    pub(crate) fn is_finished(&self) -> bool {
        self.thread.is_finished()
    }

    /// Stops the game and waits for its thread to end. A search in progress ends within one
    /// of its iterations (`vellum_search::stop`), and a requested concession is still taken and
    /// saved before the thread ends.
    pub(crate) fn join(self) {
        self.stop.store(true, Ordering::Relaxed);
        // The thread catches its game's panic itself, so joining it never fails.
        if self.thread_id.get() != Some(&thread::current().id()) {
            let _ = self.thread.join();
        }
    }
}

/// Where the game plays.
enum Driver {
    /// On its own thread, which takes each command from this channel.
    Thread(Sender<Command>),
    /// On the thread that sends each command: the command plays the game on to the human's next
    /// decision, emitting every view on the way, before the call returns. None once the game
    /// has ended, as a thread's channel closes.
    Inline(Box<Mutex<Option<Play<Emit>>>>),
}

type Emit = Box<dyn FnMut(PlayerView) + Send>;

/// Where a game stands, for a caller that watches for one that no longer moves
/// ([`crate::Sessions::progress`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progress {
    /// The game's position ([`Game::state_hash`]).
    pub state: u64,
    /// How many entries the replay's choice log holds: one per answered decision, halt and
    /// change of stops.
    pub decisions: usize,
    /// How many of the engine's default budgets the game has passed ([`Game::stalls`]): a
    /// stall the session reported while the game went on under the player's limits.
    pub stalls: usize,
}

/// The hand-overs of human seats to the agent (true) and take-backs (false) requested and not
/// yet made, oldest first ([`GameSession::hand_to_agent`]). The game makes them at its next
/// decision, even while it plays on without asking any human.
pub(crate) type Handing = Arc<Mutex<Vec<(Seat, bool)>>>;

pub(crate) type GameEdit = Box<dyn FnOnce(&mut Game) -> Option<PlayerView> + Send>;

pub(crate) enum Command {
    Choose(Answer),
    Click(ClickRequest, Sender<Result<ClickReply, SessionError>>),
    SetStops(Seat, StopsSetting),
    Cancel,
    Undo,
    /// Pass on to the human's next stop, beginning with this pass.
    PassOn(Answer),
    /// Have an agent searching with this budget answer the human's open decision.
    Delegate(Budget),
    /// Propose this shortcut of the open decision.
    Propose(crate::ipc::ProposeRequest),
    /// The seat's answer to the shortcut proposal it is asked.
    Respond(Seat, crate::protocol::ShortcutResponse),
    /// The seat withdraws the shortcut proposal it made.
    CancelProposal(Seat),
    /// Wakes the thread waiting on the human to take their concession.
    Concede,
    /// Wakes the thread waiting on a human to make the hand-overs and take-backs requested.
    Hand,
    /// Pauses the game thread until `resume` is sent or dropped.
    Pause {
        ack: Sender<()>,
        resume: Receiver<()>,
    },
    /// Runs a console callback with exclusive `&mut Game` access while paused.
    WithGame(Box<dyn FnOnce(&mut Game) + Send>),
    /// Runs `f` on `&mut Game` and publishes any returned [`PlayerView`] to the session.
    Edit(GameEdit),
}

/// Sends a pause request down `sender` and waits up to `timeout` for the game thread to pause.
pub(crate) fn pause_channel(
    sender: &Sender<Command>,
    timeout: Duration,
) -> Result<PauseGuard, PauseError> {
    let (ack_tx, ack_rx) = channel();
    let (resume_tx, resume_rx) = channel();
    sender
        .send(Command::Pause {
            ack: ack_tx,
            resume: resume_rx,
        })
        .map_err(|_| PauseError::Ended)?;
    match ack_rx.recv_timeout(timeout) {
        Ok(()) => Ok(PauseGuard::new(Some(resume_tx))),
        Err(RecvTimeoutError::Timeout) => Err(PauseError::TimedOut),
        Err(RecvTimeoutError::Disconnected) => Err(PauseError::Ended),
    }
}

/// Sends `f` to run on the game thread, publishes any returned [`PlayerView`], and waits up to
/// `timeout` for its result.
pub(crate) fn edit_game_channel<R: Send + 'static>(
    sender: &Sender<Command>,
    timeout: Duration,
    f: impl FnOnce(&mut Game) -> (R, Option<PlayerView>) + Send + 'static,
) -> Result<R, PauseError> {
    let (reply_tx, reply_rx) = channel();
    sender
        .send(Command::Edit(Box::new(move |game| {
            let (value, view) = f(game);
            let _ = reply_tx.send(value);
            view
        })))
        .map_err(|_| PauseError::Ended)?;
    match reply_rx.recv_timeout(timeout) {
        Ok(value) => Ok(value),
        Err(RecvTimeoutError::Timeout) => Err(PauseError::TimedOut),
        Err(RecvTimeoutError::Disconnected) => Err(PauseError::Ended),
    }
}

/// Sends `f` to run on the game thread and waits up to `timeout` for its result.
pub(crate) fn with_game_channel<R: Send + 'static>(
    sender: &Sender<Command>,
    timeout: Duration,
    f: impl FnOnce(&mut Game) -> R + Send + 'static,
) -> Result<R, PauseError> {
    let (reply_tx, reply_rx) = channel();
    sender
        .send(Command::WithGame(Box::new(move |game| {
            let _ = reply_tx.send(f(game));
        })))
        .map_err(|_| PauseError::Ended)?;
    match reply_rx.recv_timeout(timeout) {
        Ok(value) => Ok(value),
        Err(RecvTimeoutError::Timeout) => Err(PauseError::TimedOut),
        Err(RecvTimeoutError::Disconnected) => Err(PauseError::Ended),
    }
}

/// What a game thread calls with its session after it caught a panic that ended its game.
/// A game that ends any other way (it is over, replaced, conceded or detached) never calls it.
pub(crate) type Stopped = Box<dyn FnOnce(SessionId) + Send>;

/// What a game thread calls once with the path of the game's replay file, after the game is
/// over and its final replay has been written there ([`crate::Sessions::with_finished`]).
pub(crate) type Finished = Box<dyn FnOnce(&Path) + Send>;

/// The message a panic was raised with, for the journal.
fn panic_message(payload: &(dyn Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "a panic with no message".to_owned())
}

/// The name of the thread each game plays on.
pub const THREAD: &str = "game session";

impl GameSession {
    /// The writer of the game's replay file, if it has one.
    pub(crate) fn writer(&self) -> Option<&ReplayWriter> {
        self.writer.as_ref()
    }

    /// Starts `game`. `emit` receives every view of the human's as the game plays
    /// ([`Game::next_view`]), beginning with `first`, the view where the game already stands,
    /// if given (a resumed game's); the replay file at `replay`, if any, is rewritten before
    /// each view at which the human decides or the game ends (on a writer thread of the game's
    /// own, see [`crate::writer`]), and so is `latest`, if given.
    /// `finished`, if given, is called with that file's path once the game is over and the
    /// file holds its end.
    /// The game plays on a thread of its own, or with `inline` on the calling thread, which
    /// this call plays to the human's first decision.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn start(
        game: Game,
        first: Option<PlayerView>,
        replay: Option<PathBuf>,
        latest: Option<LatestReplay>,
        ledger: Option<Arc<Ledger>>,
        finished: Option<Finished>,
        stopped: Stopped,
        status: Arc<StatusTracker>,
        inline: bool,
        series: Option<crate::sessions::LiveMatch>,
        emit: impl FnMut(PlayerView) + Send + 'static,
    ) -> GameSession {
        let stop = game.stop_flag();
        let open = Arc::new(Mutex::new(None));
        let conceded = Arc::new(AtomicU32::new(0));
        let handing = Handing::default();
        let humans = game.humans().to_vec();
        let local = game.human().unwrap_or(Seat::P0);
        let detached = Arc::new(AtomicBool::new(false));
        // Each game has its own writer: a conceded game can still be saving its end after the
        // next game starts.
        let writer = replay.as_ref().map(|_| ReplayWriter::start());
        let session = game.session();
        status.on_start(session, replay.clone(), inline);
        let status_for_thread = Arc::clone(&status);
        let shared = Shared {
            series,
            writer: writer.clone(),
            open: Arc::clone(&open),
            conceded: Arc::clone(&conceded),
            handing: Arc::clone(&handing),
            detached: Arc::clone(&detached),
            latest,
            ledger,
            status,
            inline,
            finished: Cell::new(finished),
            left_saved: Cell::new(false),
        };
        let path = replay.clone();
        let mut thread = None;
        let thread_id = Arc::new(OnceLock::new());
        let driver = if inline {
            // A panic reaches the caller, which is a test that wants to see it: the game is
            // not forgotten and `stopped` is not called.
            drop(stopped);
            let emit: Emit = Box::new(emit);
            let mut play = Play::new(game, shared, replay, emit);
            let playing = match play.begin(first) {
                Some(end) => {
                    ended(session, end);
                    None
                }
                None => Some(play),
            };
            Driver::Inline(Box::new(Mutex::new(playing)))
        } else {
            let (commands, received) = channel();
            let faults = fault::Armed::take();
            let detached = Arc::clone(&detached);
            let id = thread_id.clone();
            thread = Some(spawn_named(THREAD, move || {
                let _ = id.set(thread::current().id());
                let play = Play::new(game, shared, replay, emit);
                // A panic must not end the thread unseen: the session forgets the dead
                // game and tells its caller, who can resume the game from its saved file.
                let played = panic::catch_unwind(AssertUnwindSafe(|| {
                    faults.arm_here();
                    run(play, first, &received)
                }));
                // Disconnect queued replies before panic recovery locks the current session.
                drop(received);
                let end = match played {
                    Ok(end) => {
                        status_for_thread.on_end(session, ThreadState::Stopped);
                        end
                    }
                    Err(payload) => {
                        let msg = panic_message(&*payload);
                        status_for_thread.on_panic(session, msg.clone());
                        journal::error(
                            "session",
                            "the game stopped: its thread panicked",
                            json!({ "session": session.0, "panic": msg }),
                        );
                        if !detached.load(Ordering::Relaxed) {
                            stopped(session);
                        }
                        "panicked"
                    }
                };
                ended(session, end);
            }));
            Driver::Thread(commands)
        };
        GameSession {
            driver,
            open,
            stop,
            detached,
            conceded,
            handing,
            humans,
            local,
            thread,
            thread_id,
            writer,
            path,
        }
    }

    /// Where the game's replay file is written, if anywhere.
    pub(crate) fn replay_path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Lets the game go, as dropping it does, and returns its thread, if it plays on one, for
    /// the session to join when it closes.
    pub(crate) fn retire(mut self) -> Option<Retired> {
        let thread = self.thread.take()?;
        let stop = Arc::clone(&self.stop);
        let thread_id = self.thread_id.clone();
        drop(self);
        Some(Retired {
            stop,
            thread,
            thread_id,
        })
    }

    /// Stops and detaches this game immediately (even if a concession was pending), flushing any
    /// already-submitted save, and returns its thread handle if it plays on one.
    pub(crate) fn abandon(self) -> Option<Retired> {
        self.conceded.store(0, Ordering::Relaxed);
        self.stop.store(true, Ordering::Relaxed);
        self.retire()
    }

    /// Clones the command channel sender when this game plays on its own thread.
    pub(crate) fn command_sender(&self) -> Option<Sender<Command>> {
        match &self.driver {
            Driver::Thread(sender) => Some(sender.clone()),
            Driver::Inline(_) => None,
        }
    }

    /// Runs `f` directly against an inline game.
    pub(crate) fn with_inline_game<R>(
        &self,
        f: impl FnOnce(&mut Game) -> R,
    ) -> Result<R, PauseError> {
        let Driver::Inline(play) = &self.driver else {
            return Err(PauseError::Ended);
        };
        let mut play = play.lock().unwrap_or_else(PoisonError::into_inner);
        let playing = play.as_mut().ok_or(PauseError::Ended)?;
        Ok(f(&mut playing.game))
    }

    /// Runs `f` directly against an inline game and publishes any returned [`PlayerView`].
    pub(crate) fn edit_inline_game<R>(
        &self,
        f: impl FnOnce(&mut Game) -> (R, Option<PlayerView>),
    ) -> Result<R, PauseError> {
        let Driver::Inline(play) = &self.driver else {
            return Err(PauseError::Ended);
        };
        let mut play = play.lock().unwrap_or_else(PoisonError::into_inner);
        let playing = play.as_mut().ok_or(PauseError::Ended)?;
        let (value, view) = f(&mut playing.game);
        if let Some(view) = view {
            playing.publish(view, true);
        }
        Ok(value)
    }

    /// Hands `command` to the game: down the thread's channel, or played at once on this thread.
    fn send(&self, command: Command) -> Result<(), SessionError> {
        match &self.driver {
            Driver::Thread(commands) => commands.send(command).map_err(|_| SessionError::Ended),
            Driver::Inline(play) => {
                let mut play = play.lock().unwrap_or_else(PoisonError::into_inner);
                let playing = play.as_mut().ok_or(SessionError::Ended)?;
                if let Some(end) = playing.command(command) {
                    ended(playing.game.session(), end);
                    *play = None;
                }
                Ok(())
            }
        }
    }

    /// Where a game played on the calling thread stands: none for one on its own thread, whose
    /// position this thread cannot read without waiting on it, or once the game has ended.
    pub(crate) fn progress(&self) -> Option<Progress> {
        let Driver::Inline(play) = &self.driver else {
            return None;
        };
        let play = play.lock().unwrap_or_else(PoisonError::into_inner);
        let game = &play.as_ref()?.game;
        Some(Progress {
            state: game.state_hash(),
            decisions: game.replay().log.len(),
            stalls: game.stalls().len(),
        })
    }
}

/// Journals why game `session` stopped playing.
fn ended(session: SessionId, why: &'static str) {
    journal::info(
        "session",
        "thread ended",
        json!({ "session": session.0, "why": why }),
    );
}

/// What the session shares with its game.
pub(super) struct Shared {
    pub(super) series: Option<crate::sessions::LiveMatch>,
    pub(super) open: Arc<Mutex<Option<OpenDecision>>>,
    /// The seats whose concessions are pending, one bit each ([`GameSession::concede_as`]).
    pub(super) conceded: Arc<AtomicU32>,
    /// The hand-overs and take-backs pending ([`GameSession::hand_to_agent`]).
    pub(super) handing: Handing,
    pub(super) detached: Arc<AtomicBool>,
    pub(super) latest: Option<LatestReplay>,
    pub(super) ledger: Option<Arc<Ledger>>,
    pub(super) status: Arc<StatusTracker>,
    pub(super) inline: bool,
    /// Writes the replay file, if the game has one.
    pub(super) writer: Option<ReplayWriter>,
    /// Taken at the first view of the game's end, so that it is called once.
    pub(super) finished: Cell<Option<Finished>>,
    /// Whether the replay was saved at a decision after the human left the game.
    pub(super) left_saved: Cell<bool>,
}

impl Drop for GameSession {
    fn drop(&mut self) {
        self.detached.store(true, Ordering::Relaxed);
        // Starting another game can follow the concede command before it reaches this thread.
        // Let the thread save that game's result even after its UI has moved on.
        let conceded = self.conceded.load(Ordering::Relaxed) != 0;
        if !conceded {
            self.stop.store(true, Ordering::Relaxed);
        }
        if let Some(writer) = &self.writer {
            // The game can still be preparing a view, even its first view on resume. Refuse
            // new saves before flushing the decisions it already submitted.
            if !conceded {
                writer.seal();
            }
            writer.flush();
        }
    }
}

/// The session thread: plays and emits each view, then waits for the human (or has the
/// stand-in answer). Commands are taken only while the human decides, so a stops change lands
/// at a definite point of the choice log. Returns why it ended, for the journal.
fn run<E: FnMut(PlayerView)>(
    mut play: Play<E>,
    first: Option<PlayerView>,
    commands: &Receiver<Command>,
) -> &'static str {
    let session = play.game.session();
    if let Some(end) = play.begin(first) {
        return end;
    }
    loop {
        play.shared
            .status
            .set_state(session, ThreadState::WaitingForHuman);
        let Ok(command) = commands.recv() else {
            return "closed";
        };
        match command {
            Command::Pause { ack, resume } => {
                play.shared.status.set_state(session, ThreadState::Paused);
                if play.shared.status.inspect_enabled() {
                    let snap = play
                        .game
                        .inspect_snapshot(play.recent_events.snapshot(), None);
                    play.shared.status.publish_inspect(session, Arc::new(snap));
                }
                play.shared.status.note_answer(session);
                let _ = ack.send(());
                let _ = resume.recv();
            }
            Command::WithGame(f) => {
                play.shared.status.set_state(session, ThreadState::Paused);
                f(&mut play.game);
                play.shared.status.note_answer(session);
            }
            Command::Edit(f) => {
                play.shared.status.set_state(session, ThreadState::Paused);
                if let Some(view) = f(&mut play.game) {
                    play.publish(view, true);
                }
                play.shared.status.note_answer(session);
            }
            other => {
                play.shared.status.set_state(session, ThreadState::Playing);
                if let Some(end) = play.command(other) {
                    return end;
                }
            }
        }
    }
}

/// A game being played and where its views go, on whichever thread plays it. Each of its
/// functions returns why the game ended, or none when it waits on the human.
struct Play<E> {
    game: Game,
    shared: Shared,
    replay: Option<PathBuf>,
    emit: E,
    recent_events: RecentEvents,
}

impl<E> Drop for Play<E> {
    /// However the game stops playing (it is over, conceded, replaced, detached, stopped or
    /// panicked), its newest replay is written before its thread ends.
    fn drop(&mut self) {
        if let Some(writer) = &self.shared.writer {
            writer.flush();
        }
    }
}

impl<E: FnMut(PlayerView)> Play<E> {
    fn new(game: Game, shared: Shared, replay: Option<PathBuf>, emit: E) -> Self {
        Self {
            game,
            shared,
            replay,
            emit,
            recent_events: RecentEvents::default(),
        }
    }

    fn publish(&mut self, view: PlayerView, reopen: bool) -> bool {
        let replay = self.replay.as_deref();
        publish_view(
            &mut self.game,
            view,
            reopen,
            &self.shared,
            replay,
            &mut self.recent_events,
            &mut self.emit,
        )
    }

    /// Emits `first`, if given, and plays on to the human's first decision.
    fn begin(&mut self, first: Option<PlayerView>) -> Option<&'static str> {
        if let Some(view) = first
            && self.publish(view, true)
        {
            return Some("replaced");
        }
        self.play_on()
    }

    /// Plays and emits each view up to a decision of the human's that the stand-in, if any,
    /// does not answer for them.
    fn play_on(&mut self) -> Option<&'static str> {
        loop {
            if self.ends_stopped() {
                return Some("stopped");
            }
            loop {
                // A hand-over takes effect before the game's next decision is made or shown.
                if self.handing() {
                    return Some("replaced");
                }
                let Some(view) = self.game.next_view() else {
                    break;
                };
                if self.publish(view, true) {
                    return Some("replaced");
                }
                if self.ends_stopped() {
                    return Some("stopped");
                }
                // The game plays on without the human: it takes their concession before the
                // agent's next decision.
                if let Some(end) = self.concession() {
                    return Some(end);
                }
            }
            if self.game.open().is_none() {
                // The game is over, or stopped.
                return Some(if self.game.is_stopped() {
                    "stopped"
                } else {
                    "over"
                });
            }
            if !self.game.answer_by_stand_in() {
                return if self.game.is_stopped() {
                    self.concession().or(Some("stopped"))
                } else {
                    None
                };
            }
        }
    }

    /// Whether the game was told to stop with no concession left to take. A session that closes
    /// stops its games, and one whose human has conceded still takes the concession first, so
    /// that its result is saved.
    fn ends_stopped(&self) -> bool {
        self.game.is_stopped() && self.shared.conceded.load(Ordering::Relaxed) == 0
    }

    /// Takes a requested concession, if any, and emits its view. Returns why the game ended,
    /// if it did.
    fn concession(&mut self) -> Option<&'static str> {
        let view = take_concession(&mut self.game, &self.shared)?;
        let over = ends(&view);
        if self.publish(view, false) {
            return Some("replaced");
        }
        over.then_some("conceded")
    }

    /// Makes the hand-overs and take-backs requested, if the game stands at a decision, and
    /// emits the view of the game after them. Returns whether a new session replaced this one.
    fn handing(&mut self) -> bool {
        if !self.game.at_decision() {
            return false;
        }
        let pending = std::mem::take(
            &mut *self
                .shared
                .handing
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        );
        let mut shown = None;
        for (seat, hand) in pending {
            let made = if hand {
                self.game.hand_to_agent(seat)
            } else {
                self.game.take_back(seat)
            };
            match made {
                Ok(view) => shown = view.or(shown),
                Err(e) => refused(&e),
            }
        }
        shown.is_some_and(|view| self.publish(view, true))
    }

    /// Takes one of the human's commands while they decide, and plays on from it.
    fn command(&mut self, command: Command) -> Option<&'static str> {
        let game = &mut self.game;
        let shown = match command {
            // A click that answers its prompt plays the game on.
            Command::Click(request, to) => {
                click(game, &self.shared, request, &to);
                None
            }
            // The session checked the answer against the open decision, which only the game's
            // own player changes.
            Command::Choose(answer) => {
                game.choose(answer);
                None
            }
            Command::PassOn(answer) => {
                game.pass_on(answer);
                None
            }
            // The session checked that the open decision offers it. A proposal that waits on a
            // human's answer shows each seat where it stands; one every player answered at
            // once has started its run, which plays on.
            Command::Propose(request) => match game.propose(&request) {
                Err(e) => {
                    refused(&e);
                    // Nothing happened: the decision is shown again.
                    Some((game.redraw(), true))
                }
                Ok(()) => game.open().is_some().then(|| (game.redraw(), true)),
            },
            // The session checked that the proposal asks the seat: the next player is asked,
            // or the run starts and plays on.
            Command::Respond(seat, response) => match game.respond_shortcut(seat, response) {
                Err(e) => {
                    refused(&e);
                    Some((game.redraw(), true))
                }
                Ok(()) => game.open().is_some().then(|| (game.redraw(), true)),
            },
            // The session checked that the seat proposed it: their priority opens again.
            Command::CancelProposal(seat) => {
                if let Err(e) = game.cancel_proposal(seat) {
                    refused(&e);
                }
                Some((game.redraw(), true))
            }
            // The session checked that the decision is open, so only an agent that cannot be
            // made refuses, and the decision is shown again for the human to answer.
            Command::Delegate(budget) => game.delegate(budget).err().map(|refusal| {
                let (e, view) = *refusal;
                refused(&e);
                (view, true)
            }),
            // The session checked that the open decision can go back.
            Command::Undo => game.undo().map_err(|e| refused(&e)).ok().map(|v| (v, true)),
            Command::Cancel => game
                .cancel()
                .map_err(|e| refused(&e))
                .ok()
                .map(|v| (v, true)),
            Command::Concede => {
                if let Some(end) = self.concession() {
                    return Some(end);
                }
                None
            }
            Command::SetStops(seat, stops) => (game.set_stops_as(seat, stops))
                .map_err(|e| refused(&e))
                .ok()
                .map(|v| (v, false)),
            // `play_on` makes the hand-overs before it plays on.
            Command::Hand | Command::Pause { .. } | Command::WithGame(_) | Command::Edit(_) => None,
        };
        if let Some((view, reopen)) = shown
            && self.publish(view, reopen)
        {
            return Some("replaced");
        }
        // At a decision still open, the game shows no next view and the stand-in, if any,
        // answers it.
        self.play_on()
    }
}
