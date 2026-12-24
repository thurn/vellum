//! Reporting a random game that does not end.
//!
//! The nightly `fuzz` audit stops a command at its time limit. When one game of a search took
//! that long, the search ended with no result: nothing named the game, and the audit's CPU time
//! counted as unused. Each search therefore holds an [`Overlong`] while it plays a game.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

/// How long one game may take. Nearly every game ends within seconds, so this catches a game
/// that is stuck or a check that tries far too much, never one that is merely slow. It is
/// shorter than the 450 seconds the audit gives a search beside three others.
const LIMIT: Duration = Duration::from_secs(300);

/// Held while a random game is played. In a long run (`VELLUM_FUZZ_GAMES` is set), a game that
/// passes [`LIMIT`] is printed as the search's first failure, and the process ends as a failed
/// test does.
pub struct Overlong {
    /// Dropped with the game, which ends the thread that waits for it.
    _playing: Option<Sender<()>>,
}

impl Overlong {
    /// Watches the game that `game` describes well enough to play it again.
    #[must_use]
    pub fn watch(game: String) -> Overlong {
        if std::env::var_os("VELLUM_FUZZ_GAMES").is_none() {
            return Overlong { _playing: None };
        }
        let (playing, ended) = channel();
        std::thread::spawn(move || {
            if passes(&ended, LIMIT) {
                // `tools/src/vellum_tools/ignite/rest.py` reads "first failure fuzz::" as a
                // failure of the search, and cargo reports exit code 101 as a failed test.
                eprintln!(
                    "first failure fuzz::overlong {game}: still playing after {} seconds",
                    LIMIT.as_secs()
                );
                std::process::exit(101);
            }
        });
        Overlong {
            _playing: Some(playing),
        }
    }
}

/// Whether the game is still being played once `limit` has passed.
fn passes(ended: &Receiver<()>, limit: Duration) -> bool {
    ended.recv_timeout(limit) == Err(RecvTimeoutError::Timeout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_game_still_being_played_is_overlong() {
        let (playing, ended) = channel();
        assert!(passes(&ended, Duration::ZERO));
        drop(playing);
        assert!(!passes(&ended, LIMIT));
    }
}
