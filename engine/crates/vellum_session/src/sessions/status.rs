//! Lock-free status snapshot of [`super::Sessions`] for the debug console.
//!
//! `status` must answer even while the game thread is spinning or searching, so it never takes
//! `Sessions::current` or any lock held during play. Thread state, last-answer timestamp and
//! leaked-thread count live in atomics; metadata updated only between decisions lives in a
//! small `Mutex<Snapshot>` that is locked only long enough to copy a few fields.

use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::{Duration, Instant};

use super::inspect::InspectSnapshot;
use crate::protocol::{DecisionId, Kind, SessionId};

/// Monotonic origin for atomic timestamps in [`StatusTracker`].
static ORIGIN: LazyLock<Instant> = LazyLock::new(Instant::now);

fn now_ms_plus_one() -> u64 {
    let ms = u64::try_from(ORIGIN.elapsed().as_millis()).unwrap_or(u64::MAX - 1);
    ms.saturating_add(1)
}

/// The state of the session's game thread, stored in an atomic so it can be read without
/// waiting on any lock.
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
    fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Playing,
            2 => Self::Thinking,
            3 => Self::WaitingForHuman,
            4 => Self::Paused,
            5 => Self::Stopped,
            6 => Self::Panicked,
            7 => Self::Inline,
            _ => Self::Idle,
        }
    }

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
}

/// Shared tracker owned by [`super::Sessions`] and updated by the game thread between
/// decisions.
pub(crate) struct StatusTracker {
    thread_state: AtomicU8,
    /// `0` means no answer/view yet; otherwise `elapsed_ms_since_origin + 1`.
    last_answer_ms: AtomicU64,
    leaked_threads: AtomicU32,
    inspect_enabled: AtomicBool,
    snapshot: Mutex<Snapshot>,
    inspect: Mutex<Option<Arc<InspectSnapshot>>>,
}

impl Default for StatusTracker {
    fn default() -> Self {
        Self {
            thread_state: AtomicU8::new(ThreadState::Idle as u8),
            last_answer_ms: AtomicU64::new(0),
            leaked_threads: AtomicU32::new(0),
            inspect_enabled: AtomicBool::new(false),
            snapshot: Mutex::new(Snapshot::default()),
            inspect: Mutex::new(None),
        }
    }
}

impl StatusTracker {
    pub(crate) fn enable_inspect(&self) {
        self.inspect_enabled.store(true, Ordering::Relaxed);
    }

    #[inline]
    pub(crate) fn inspect_enabled(&self) -> bool {
        self.inspect_enabled.load(Ordering::Relaxed)
    }

    pub(crate) fn publish_inspect(&self, snap: Arc<InspectSnapshot>) {
        *self.inspect.lock().unwrap_or_else(PoisonError::into_inner) = Some(snap);
    }

    pub(crate) fn inspect_snapshot(&self) -> Option<Arc<InspectSnapshot>> {
        self.inspect
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
    pub(crate) fn set_state(&self, state: ThreadState) {
        self.thread_state.store(state as u8, Ordering::Relaxed);
    }

    pub(crate) fn note_answer(&self) {
        self.last_answer_ms
            .store(now_ms_plus_one(), Ordering::Relaxed);
    }

    pub(crate) fn note_leaked(&self) -> u32 {
        self.leaked_threads.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub(crate) fn on_start(&self, session: SessionId, replay: Option<PathBuf>, inline: bool) {
        {
            let mut snap = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
            snap.session = Some(session);
            snap.replay = replay;
            snap.turn = None;
            snap.decisions = 0;
            snap.open_decision = None;
        }
        *self.inspect.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.note_answer();
        self.set_state(if inline {
            ThreadState::Inline
        } else {
            ThreadState::Playing
        });
    }

    pub(crate) fn on_view(
        &self,
        session: SessionId,
        turn: u16,
        decisions: usize,
        open_decision: Option<OpenDecisionSummary>,
        state: ThreadState,
    ) {
        {
            let mut snap = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
            if snap.session == Some(session) {
                snap.turn = Some(turn);
                snap.decisions = decisions;
                snap.open_decision = open_decision;
            }
        }
        self.note_answer();
        self.set_state(state);
    }

    pub(crate) fn on_panic(&self, session: SessionId, message: String) {
        {
            let mut snap = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
            snap.last_panic = Some(message);
            if snap.session == Some(session) {
                snap.session = None;
                snap.open_decision = None;
            }
        }
        *self.inspect.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.note_answer();
        self.set_state(ThreadState::Panicked);
    }

    pub(crate) fn on_end(&self, session: SessionId, state: ThreadState) {
        let mut snap = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
        if snap.session == Some(session) {
            snap.open_decision = None;
            drop(snap);
            self.set_state(state);
        }
    }

    pub(crate) fn on_abandon(&self, session: SessionId) {
        {
            let mut snap = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
            if snap.session == Some(session) {
                snap.session = None;
                snap.open_decision = None;
            }
        }
        *self.inspect.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.set_state(ThreadState::Idle);
    }

    pub(crate) fn snapshot(&self) -> SessionStatus {
        let thread_state = ThreadState::from_u8(self.thread_state.load(Ordering::Relaxed));
        let last_ms = self.last_answer_ms.load(Ordering::Relaxed);
        let last_answer_age = if last_ms == 0 {
            None
        } else {
            let now = now_ms_plus_one();
            Some(Duration::from_millis(now.saturating_sub(last_ms)))
        };
        let leaked_threads = self.leaked_threads.load(Ordering::Relaxed);
        let snap = self.snapshot.lock().unwrap_or_else(PoisonError::into_inner);
        SessionStatus {
            session: snap.session,
            replay: snap.replay.clone(),
            turn: snap.turn,
            decisions: snap.decisions,
            open_decision: snap.open_decision,
            thread_state,
            last_answer_age,
            last_panic: snap.last_panic.clone(),
            leaked_threads,
        }
    }
}
