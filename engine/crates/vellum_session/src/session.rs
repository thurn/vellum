//! `GameSession`: a [`Game`] on its own thread (architecture §19.2), so agents think without
//! blocking IPC. The human's answers arrive by [`GameSession::choose`]; views leave through
//! the callback the session was started with.
//!
//! A test that needs a game to be a function of its seed and its inputs plays it on the
//! calling thread instead ([`crate::Sessions::on_calling_thread`]): each command plays the game
//! on to the human's next decision before it returns, through the same code the thread runs.

mod publish;

use std::any::Any;
use std::cell::Cell;
use std::panic::{self, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::json;
use vellum_search::Budget;
use vellum_threads::{Handle, spawn_named};

use crate::game::{Answer, Game, OpenDecision};
use crate::ipc::ChooseRequest;
use crate::ledger::Ledger;
use crate::prompt::{ClickReply, ClickRequest};
use crate::protocol::{DecisionId, PlayerView, SessionId, StopsSetting};
use crate::sessions::inspect::RecentEvents;
use crate::sessions::{LatestReplay, PauseError, PauseGuard, StatusTracker, ThreadState};
use crate::writer::ReplayWriter;
use crate::{SessionError, fault, journal};
use publish::{click, ends, publish_view, refused, take_concession};

/// A game against an agent, running on its own thread or on the caller's. Dropping it detaches
/// the view stream and stops play at the next decision, where any pending concession is taken.
pub(crate) struct GameSession {
    driver: Driver,
    /// The human's open decision, as the game last emitted it; none once it is answered.
    open: Arc<Mutex<Option<OpenDecision>>>,
    /// The game's stop flag ([`Game::stop_flag`]).
    stop: Arc<AtomicBool>,
    detached: Arc<AtomicBool>,
    /// Set when the human requests a concession, which the game takes at the next decision
    /// even while it plays on without them.
    conceded: Arc<AtomicBool>,
    /// The game's thread, if it plays on one.
    thread: Option<Handle<()>>,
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
        let _ = self.thread.join();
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

pub(crate) type GameEdit = Box<dyn FnOnce(&mut Game) -> Option<PlayerView> + Send>;

pub(crate) enum Command {
    Choose(Answer),
    Click(ClickRequest, Sender<Result<ClickReply, SessionError>>),
    SetStops(StopsSetting),
    Cancel,
    Undo,
    /// Pass on to the human's next stop, beginning with this pass.
    PassOn(Answer),
    /// Have an agent searching with this budget answer the human's open decision.
    Delegate(Budget),
    /// Start this combo shortcut of the open decision, for this many iterations.
    Combo(u16, u32),
    /// Wakes the thread waiting on the human to take their concession.
    Concede,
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
        emit: impl FnMut(PlayerView) + Send + 'static,
    ) -> GameSession {
        let stop = game.stop_flag();
        let open = Arc::new(Mutex::new(None));
        let conceded = Arc::new(AtomicBool::new(false));
        let detached = Arc::new(AtomicBool::new(false));
        // Each game has its own writer: a conceded game can still be saving its end after the
        // next game starts.
        let writer = replay.as_ref().map(|_| ReplayWriter::start());
        let session = game.session();
        status.on_start(session, replay.clone(), inline);
        let status_for_thread = Arc::clone(&status);
        let shared = Shared {
            writer: writer.clone(),
            open: Arc::clone(&open),
            conceded: Arc::clone(&conceded),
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
        let driver = if inline {
            // A panic reaches the caller, which is a test that wants to see it: the game is
            // not forgotten and `stopped` is not called.
            drop(stopped);
            let emit: Emit = Box::new(emit);
            let mut play = Play {
                game,
                shared,
                replay,
                emit,
                recent_events: RecentEvents::default(),
            };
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
            thread = Some(spawn_named(THREAD, move || {
                let play = Play {
                    game,
                    shared,
                    replay,
                    emit,
                    recent_events: RecentEvents::default(),
                };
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
            thread,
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
        drop(self);
        Some(Retired { stop, thread })
    }

    /// Stops and detaches this game immediately (even if a concession was pending), flushing any
    /// already-submitted save, and returns its thread handle if it plays on one.
    pub(crate) fn abandon(mut self) -> Option<Retired> {
        self.conceded.store(false, Ordering::Relaxed);
        self.stop.store(true, Ordering::Relaxed);
        let thread = self.thread.take();
        let stop = Arc::clone(&self.stop);
        drop(self);
        thread.map(|thread| Retired { stop, thread })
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

    /// Answers the human's open decision `id` with its candidate `index`. On its own thread
    /// the game takes it later; the next view arrives through `emit`.
    pub(crate) fn choose(&self, request: ChooseRequest) -> Result<(), SessionError> {
        let answer = {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            let answer = open
                .ok_or(SessionError::NotDeciding)?
                .answer(request.decision, request.index)?;
            *open = None;
            answer
        };
        let answer = if request.continuation == Some(true) {
            answer.as_continuation()
        } else {
            answer
        };
        self.send(Command::Choose(answer))
    }

    /// Checks and sends the click while the caller still holds the current session lock.
    pub(crate) fn send_click(
        &self,
        request: ClickRequest,
        reply: Sender<Result<ClickReply, SessionError>>,
    ) -> Result<(), SessionError> {
        self.open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .ok_or(SessionError::NotDeciding)?
            .answer(request.decision, crate::CandidateIndex(0))?;
        self.send(Command::Click(request, reply))
    }

    /// Takes back the cast the human's open decision `id` is part of ([`Game::cancel`]). The
    /// view of their priority again arrives through `emit`.
    pub(crate) fn cancel(&self, id: DecisionId) -> Result<(), SessionError> {
        {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            open.ok_or(SessionError::NotDeciding)?.cancel(id)?;
            *open = None;
        }
        self.send(Command::Cancel)
    }

    /// Takes back the human's latest answer from their open decision `id` ([`Game::undo`]).
    /// The view of the decision it answered arrives through `emit`.
    pub(crate) fn undo(&self, id: DecisionId) -> Result<(), SessionError> {
        {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            open.ok_or(SessionError::NotDeciding)?.undo(id)?;
            *open = None;
        }
        self.send(Command::Undo)
    }

    /// Starts the combo shortcut `offer` of the human's open decision `id`, for `count`
    /// iterations where the offer lets the human choose ([`Game::combo`]). The views of the
    /// run arrive through `emit`.
    pub(crate) fn combo(&self, id: DecisionId, offer: u16, count: u32) -> Result<(), SessionError> {
        {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            open.ok_or(SessionError::NotDeciding)?.combo(id, offer)?;
            *open = None;
        }
        self.send(Command::Combo(offer, count))
    }

    /// Passes on from the human's open decision `id` to their next stop ([`Game::pass_on`]).
    /// The next view arrives through `emit`.
    pub(crate) fn pass_on(&self, id: DecisionId) -> Result<(), SessionError> {
        let answer = {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            let answer = open.ok_or(SessionError::NotDeciding)?.pass_on(id)?;
            *open = None;
            answer
        };
        self.send(Command::PassOn(answer))
    }

    /// Has an agent searching with `budget` answer the human's open decision `id` for them
    /// ([`Game::delegate`]). The next view arrives through `emit`.
    pub(crate) fn delegate(&self, id: DecisionId, budget: Budget) -> Result<(), SessionError> {
        {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            open.ok_or(SessionError::NotDeciding)?
                .answer(id, crate::CandidateIndex(0))?;
            *open = None;
        }
        self.send(Command::Delegate(budget))
    }

    /// Changes the human's priority stops. It takes effect at their next decision, or at the
    /// open one, whose view is emitted again with the new setting.
    pub(crate) fn set_stops(&self, stops: StopsSetting) -> Result<(), SessionError> {
        self.send(Command::SetStops(stops))
    }

    /// The human concedes ([`Game::concede`]). The view of the game's end arrives through
    /// `emit` at the next decision, theirs or before the agent's next one.
    pub(crate) fn concede(&self) -> Result<(), SessionError> {
        self.conceded.store(true, Ordering::Relaxed);
        *self.open.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.send(Command::Concede)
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
    pub(super) open: Arc<Mutex<Option<OpenDecision>>>,
    pub(super) conceded: Arc<AtomicBool>,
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
        let conceded = self.conceded.load(Ordering::Relaxed);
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
            if self.game.is_stopped() {
                return Some("stopped");
            }
            while let Some(view) = self.game.next_view() {
                if self.publish(view, true) {
                    return Some("replaced");
                }
                if self.game.is_stopped() {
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
                    Some("stopped")
                } else {
                    None
                };
            }
        }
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
            // The session checked that the open decision offers it.
            Command::Combo(offer, count) => game
                .combo(offer, count)
                .err()
                .map(|e| {
                    refused(&e);
                    // Nothing happened: the decision is shown again.
                    game.redraw()
                })
                .map(|v| (v, true)),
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
            Command::SetStops(stops) => (game.set_stops(stops))
                .map_err(|e| refused(&e))
                .ok()
                .map(|v| (v, false)),
            Command::Pause { .. } | Command::WithGame(_) | Command::Edit(_) => None,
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
