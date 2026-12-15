//! Status of [`super::Sessions`] for the debug console.
//!
//! A game thread can outlive the game the console abandoned. Check its session and update
//! the snapshot under the same lock so a new game cannot start between the two. The game
//! never holds this lock while playing, searching or building an inspection snapshot.

use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use super::inspect::InspectSnapshot;
use crate::protocol::{DecisionId, Kind, SessionId};

/// What the session's game thread is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum ThreadState {
    /// No game is in progress.
    #[default]
    Idle = 0,
    /// The game thread is stepping the engine between decisions.
    Playing = 1,
    /// An AI agent is searching for a move.
    Thinking = 2,
    /// The game thread is waiting for the human to answer an open decision.
    WaitingForHuman = 3,
    /// The game thread is paused for a console command.
    Paused = 4,
    /// The game ended or was stopped.
    Stopped = 5,
    /// The game thread caught a panic.
    Panicked = 6,
    /// The game runs inline on the caller's thread (`SyncSession`).
    Inline = 7,
}

impl ThreadState {
    /// Short lowercase label for console output.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Playing => "playing",
            Self::Thinking => "thinking",
            Self::WaitingForHuman => "waiting",
            Self::Paused => "paused",
            Self::Stopped => "stopped",
            Self::Panicked => "panicked",
            Self::Inline => "inline",
        }
    }
}

impl fmt::Display for ThreadState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Summary of the human's currently open decision, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpenDecisionSummary {
    pub id: DecisionId,
    pub kind: Kind,
    pub candidates: usize,
}

/// A point-in-time status snapshot of [`super::Sessions`], read without taking any lock held
/// while the game thread plays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SessionStatus {
    /// The active game's session id, or `None` when no game is in progress.
    pub session: Option<SessionId>,
    /// The active game's replay file path, if it is saved to disk.
    pub replay: Option<PathBuf>,
    /// The latest turn number emitted by the active game, if any.
    pub turn: Option<u16>,
    /// How many log entries the active game's replay had at its last published view.
    pub decisions: usize,
    /// The human's open decision at the last published view, if any.
    pub open_decision: Option<OpenDecisionSummary>,
    /// Current state of the game thread.
    pub thread_state: ThreadState,
    /// Time elapsed since the game thread last published a view or answered a command.
    pub last_answer_age: Option<Duration>,
    /// The most recent game-thread panic message, if any.
    pub last_panic: Option<String>,
    /// Number of abandoned game threads that did not stop within the timeout and were detached.
    pub leaked_threads: u32,
}

#[derive(Default)]
struct Snapshot {
    session: Option<SessionId>,
    replay: Option<PathBuf>,
    turn: Option<u16>,
    decisions: usize,
    open_decision: Option<OpenDecisionSummary>,
    last_panic: Option<String>,
    thread_state: ThreadState,
    last_answer: Option<Instant>,
    inspect: Option<Arc<InspectSnapshot>>,
}

#[derive(Default)]
pub(crate) struct StatusTracker {
    leaked_threads: AtomicU32,
    inspect_enabled: AtomicBool,
    snapshot: Mutex<Snapshot>,
}

impl StatusTracker {
    fn lock(&self) -> MutexGuard<'_, Snapshot> {
        self.snapshot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn update(&self, session: SessionId, change: impl FnOnce(&mut Snapshot)) {
        let mut snap = self.lock();
        if snap.session == Some(session) {
            change(&mut snap);
        }
    }

    pub(crate) fn enable_inspect(&self) {
        self.inspect_enabled.store(true, Ordering::Relaxed);
    }

    pub(crate) fn inspect_enabled(&self) -> bool {
        self.inspect_enabled.load(Ordering::Relaxed)
    }

    pub(crate) fn publish_inspect(&self, session: SessionId, inspect: Arc<InspectSnapshot>) {
        self.update(session, |snap| snap.inspect = Some(inspect));
    }

    pub(crate) fn inspect_snapshot(&self) -> Option<Arc<InspectSnapshot>> {
        self.lock().inspect.clone()
    }

    pub(crate) fn set_state(&self, session: SessionId, state: ThreadState) {
        self.update(session, |snap| snap.thread_state = state);
    }

    pub(crate) fn note_answer(&self, session: SessionId) {
        self.update(session, |snap| snap.last_answer = Some(Instant::now()));
    }

    pub(crate) fn note_leaked(&self) -> u32 {
        self.leaked_threads.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub(crate) fn on_start(&self, session: SessionId, replay: Option<PathBuf>, inline: bool) {
        let mut snap = self.lock();
        *snap = Snapshot {
            session: Some(session),
            replay,
            last_panic: snap.last_panic.take(),
            last_answer: Some(Instant::now()),
            thread_state: if inline {
                ThreadState::Inline
            } else {
                ThreadState::Playing
            },
            ..Snapshot::default()
        };
    }

    pub(crate) fn on_view(
        &self,
        session: SessionId,
        turn: u16,
        decisions: usize,
        open_decision: Option<OpenDecisionSummary>,
        state: ThreadState,
    ) {
        self.update(session, |snap| {
            snap.turn = Some(turn);
            snap.decisions = decisions;
            snap.open_decision = open_decision;
            snap.last_answer = Some(Instant::now());
            snap.thread_state = state;
        });
    }

    pub(crate) fn on_panic(&self, session: SessionId, message: String) {
        self.update(session, |snap| {
            snap.last_panic = Some(message);
            snap.session = None;
            snap.open_decision = None;
            snap.inspect = None;
            snap.last_answer = Some(Instant::now());
            snap.thread_state = ThreadState::Panicked;
        });
    }

    pub(crate) fn on_end(&self, session: SessionId, state: ThreadState) {
        self.update(session, |snap| {
            snap.open_decision = None;
            snap.thread_state = state;
        });
    }

    pub(crate) fn on_abandon(&self, session: SessionId) {
        self.update(session, |snap| {
            snap.session = None;
            snap.open_decision = None;
            snap.inspect = None;
            snap.thread_state = ThreadState::Idle;
        });
    }

    pub(crate) fn snapshot(&self) -> SessionStatus {
        let snap = self.lock();
        SessionStatus {
            session: snap.session,
            replay: snap.replay.clone(),
            turn: snap.turn,
            decisions: snap.decisions,
            open_decision: snap.open_decision,
            thread_state: snap.thread_state,
            last_answer_age: snap.last_answer.map(|when| when.elapsed()),
            last_panic: snap.last_panic.clone(),
            leaked_threads: self.leaked_threads.load(Ordering::Relaxed),
        }
    }
}
