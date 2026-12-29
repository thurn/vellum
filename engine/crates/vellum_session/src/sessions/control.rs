//! Console control over a running game session: [`Sessions::status`], pausing the
//! game thread ([`Sessions::pause`], [`Sessions::with_paused_game`]), and abandoning a hung or
//! searching game ([`Sessions::abandon`]).

use std::fmt;
use std::sync::OnceLock;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::json;

use super::Sessions;
use super::status::SessionStatus;
use crate::game::Game;
use crate::journal;
use crate::protocol::SessionId;

/// Why pausing or accessing the game thread failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseError {
    /// No game is currently in progress.
    NoGame,
    /// The game thread did not answer within the timeout.
    TimedOut,
    /// The game ended before it could handle the request.
    Ended,
}

impl fmt::Display for PauseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoGame => f.write_str("no game in progress"),
            Self::TimedOut => f.write_str("game thread did not answer in time"),
            Self::Ended => f.write_str("game ended before handling the request"),
        }
    }
}

impl std::error::Error for PauseError {}

/// Holds the game thread paused until dropped. Dropping it resumes the game thread.
pub struct PauseGuard {
    resume: Option<Sender<()>>,
}

impl PauseGuard {
    pub(crate) fn new(resume: Option<Sender<()>>) -> Self {
        Self { resume }
    }
}

impl Drop for PauseGuard {
    fn drop(&mut self) {
        if let Some(resume) = self.resume.take() {
            let _ = resume.send(());
        }
    }
}

/// Result of [`Sessions::abandon`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbandonOutcome {
    /// No game was in progress.
    NoGame,
    /// The game thread stopped within the timeout and was joined cleanly.
    Stopped { session: SessionId },
    /// The game thread did not stop within the timeout; it was detached and recorded as leaked.
    Leaked {
        session: SessionId,
        leaked_threads: u32,
    },
}

impl Sessions {
    /// Returns a status snapshot of this session without taking any lock held while
    /// the game thread plays.
    #[must_use]
    pub fn status(&self) -> SessionStatus {
        self.status.snapshot()
    }

    /// Enables publishing of [`super::InspectSnapshot`]s on the game thread. Until this is
    /// called (when the debug console is opened), no snapshot is cloned or published.
    pub fn enable_inspect(&self) {
        self.status.enable_inspect();
    }

    /// Returns the latest published [`super::InspectSnapshot`], if any, without waiting on the
    /// game thread.
    #[must_use]
    pub fn inspect_snapshot(&self) -> Option<std::sync::Arc<super::InspectSnapshot>> {
        self.status.inspect_snapshot()
    }

    /// Sends a pause request to the game thread and waits up to `timeout` for it to pause.
    /// Dropping the returned [`PauseGuard`] resumes the game thread.
    ///
    /// For an inline (`on_calling_thread`) session, returns a no-op guard immediately.
    ///
    /// # Errors
    ///
    /// Returns [`PauseError::NoGame`] when no game is in progress, [`PauseError::TimedOut`]
    /// when the game thread does not answer within `timeout`, or [`PauseError::Ended`] when the
    /// game ends before pausing.
    pub fn pause(&self, timeout: Duration) -> Result<PauseGuard, PauseError> {
        let sender = {
            let current = self.lock();
            let Some((_, game)) = current.game.as_ref() else {
                return Err(PauseError::NoGame);
            };
            game.command_sender()
        };
        let Some(sender) = sender else {
            // Inline game: no separate thread is running between calls.
            return Ok(PauseGuard::new(None));
        };
        crate::session::pause_channel(&sender, timeout)
    }

    /// Runs `f` with exclusive `&mut Game` access on the game thread (or inline), waiting up to
    /// `timeout` for the game thread to accept and complete it.
    ///
    /// # Errors
    ///
    /// Returns [`PauseError::NoGame`], [`PauseError::TimedOut`], or [`PauseError::Ended`].
    pub fn with_paused_game<R: Send + 'static>(
        &self,
        timeout: Duration,
        f: impl FnOnce(&mut Game) -> R + Send + 'static,
    ) -> Result<R, PauseError> {
        let sender = {
            let current = self.lock();
            let Some((_, game)) = current.game.as_ref() else {
                return Err(PauseError::NoGame);
            };
            if let Some(sender) = game.command_sender() {
                Some(sender)
            } else {
                return game.with_inline_game(f);
            }
        };
        let sender = sender.expect("threaded branch returned Some");
        crate::session::with_game_channel(&sender, timeout, f)
    }

    /// Runs `f` with exclusive `&mut Game` access and publishes any returned [`crate::PlayerView`]
    /// to the session's latest view, status tracker, and save writer.
    ///
    /// # Errors
    ///
    /// Returns [`PauseError::NoGame`], [`PauseError::TimedOut`], or [`PauseError::Ended`].
    pub fn with_game_and_publish<R: Send + 'static>(
        &self,
        timeout: Duration,
        f: impl FnOnce(&mut Game) -> (R, Option<crate::PlayerView>) + Send + 'static,
    ) -> Result<R, PauseError> {
        let sender = {
            let current = self.lock();
            let Some((_, game)) = current.game.as_ref() else {
                return Err(PauseError::NoGame);
            };
            if let Some(sender) = game.command_sender() {
                Some(sender)
            } else {
                return game.edit_inline_game(f);
            }
        };
        let sender = sender.expect("threaded branch returned Some");
        crate::session::edit_game_channel(&sender, timeout, f)
    }

    /// Stops and detaches the current game. Sets the game's stop flag (ending both AI search
    /// iterations and engine step/apply loops), forgets the game from this session, and waits
    /// up to `timeout` for its thread to exit. If the thread is still running after `timeout`,
    /// it is detached and recorded as leaked in [`Sessions::status`].
    pub fn abandon(&self, timeout: Duration) -> AbandonOutcome {
        let (session, retired) = {
            let mut current = self.lock();
            let Some(session) = current.session() else {
                return AbandonOutcome::NoGame;
            };
            if let Some(series) = current.series.take() {
                series.abandon();
            }
            current.replay = None;
            current.moves = None;
            current.forgotten = Some(session);
            self.status.on_abandon(session);
            let retired = current.game.take().and_then(|(_, game)| game.abandon());
            (session, retired)
        };
        journal::warn("session", "game abandoned", json!({ "session": session.0 }));
        let Some(retired) = retired else {
            return AbandonOutcome::Stopped { session };
        };
        let start = Instant::now();
        while !retired.is_finished() {
            let remaining = timeout.saturating_sub(start.elapsed());
            if remaining.is_zero() {
                let leaked_threads = self.status.note_leaked();
                journal::error(
                    "session",
                    "abandoned game thread did not stop in time; detaching as leaked",
                    json!({
                        "session": session.0,
                        "wait_ms": timeout.as_millis(),
                        "leaked_threads": leaked_threads,
                    }),
                );
                // Detach without joining so the caller is not blocked on a hung thread.
                drop(retired);
                return AbandonOutcome::Leaked {
                    session,
                    leaked_threads,
                };
            }
            std::thread::sleep(remaining.min(Duration::from_millis(10)));
        }
        retired.join();
        AbandonOutcome::Stopped { session }
    }
}

/// The commit of this build, as replay files record it: `-dirty` marks a checkout with
/// uncommitted changes.
pub(super) fn build_commit() -> &'static str {
    static COMMIT: OnceLock<String> = OnceLock::new();
    COMMIT.get_or_init(|| match crate::bugs::commit() {
        (commit, true) => format!("{commit}-dirty"),
        (commit, false) => commit,
    })
}

pub(super) fn clock_seed() -> u64 {
    // The low 64 bits of the nanoseconds: any seed will do.
    #[allow(clippy::cast_possible_truncation)]
    let seed = now().as_nanos() as u64;
    seed
}

pub(super) fn now() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}
