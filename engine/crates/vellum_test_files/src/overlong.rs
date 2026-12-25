//! Ending a random search in time to report a result.
//!
//! The nightly `fuzz` audit stops a command at its time limit, 450 seconds for a search beside
//! three others, and a search stopped there has no result: nothing names the game it was
//! playing, and the audit counts its CPU time as unused. Every new card makes random games
//! slower, so no fixed number of games stays under that limit. The audit therefore sets
//! `VELLUM_FUZZ_SECONDS`, after which a search starts no further game ([`in_time`],
//! [`out_of_time`]) and which bounds how long it shrinks one ([`max_shrink_ms`]). `just fuzz`
//! sets no time, and plays every game asked for. Every long run (`VELLUM_FUZZ_GAMES` is set)
//! holds an [`Overlong`] while it plays a game.

use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

/// The variable that says for how many seconds one process's searches go on starting games.
/// `FUZZ_SECONDS` in `tools/src/vellum_tools/ignite/rest.py` sets it for the audit, so that it
/// and [`LIMIT`] together leave the audit's limit some room.
const SECONDS_ENV: &str = "VELLUM_FUZZ_SECONDS";

/// How long one game may take. Nearly every game ends within seconds, so this catches a game
/// that is stuck or a check that tries far too much, never one that is merely slow.
const LIMIT: Duration = Duration::from_secs(220);

/// How long a search with a time limit shrinks a failing game, which it has reported by then.
const SHRINK: Duration = Duration::from_secs(60);

/// The time this process's searches were given, if they were given one.
fn search_time() -> Option<Duration> {
    let seconds = std::env::var(SECONDS_ENV).ok()?;
    Some(Duration::from_secs(
        seconds.parse().expect("a number of seconds"),
    ))
}

/// Whether the search time is used, so that a search should end with what it has played. The
/// time starts at the first call, which every search makes before its first game.
#[must_use]
pub fn out_of_time() -> bool {
    static ENDS: OnceLock<Option<Instant>> = OnceLock::new();
    ENDS.get_or_init(|| search_time().map(|time| Instant::now() + time))
        .is_some_and(|ends| Instant::now() >= ends)
}

/// The games of a search: the first, then each one that starts before the search is
/// [`out_of_time`]. A search that stops early prints how many games it played.
pub fn in_time<T>(games: impl IntoIterator<Item = T>) -> impl Iterator<Item = T> {
    until(games, out_of_time)
}

fn until<T>(
    games: impl IntoIterator<Item = T>,
    mut over: impl FnMut() -> bool,
) -> impl Iterator<Item = T> {
    games
        .into_iter()
        .enumerate()
        .take_while(move |&(played, _)| {
            let stop = over() && played > 0;
            if stop {
                let thread = std::thread::current();
                let test = thread.name().unwrap_or_default();
                eprintln!("{test} stopped after {played} games: its time is used");
            }
            !stop
        })
        .map(|(_, game)| game)
}

/// proptest's `max_shrink_time`: a minute in a search with a time limit, and otherwise none.
#[must_use]
pub fn max_shrink_ms() -> u32 {
    search_time().map_or(0, |_| u32::try_from(SHRINK.as_millis()).unwrap_or(u32::MAX))
}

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
    fn a_search_out_of_time_plays_its_first_game_and_stops() {
        assert_eq!(until(5..9, || true).collect::<Vec<_>>(), [5]);
        assert_eq!(until(5..9, || false).collect::<Vec<_>>(), [5, 6, 7, 8]);
        let mut asked = 0;
        let third = || {
            asked += 1;
            asked > 2
        };
        assert_eq!(until(5..9, third).collect::<Vec<_>>(), [5, 6]);
    }

    #[test]
    fn only_a_game_still_being_played_is_overlong() {
        let (playing, ended) = channel();
        assert!(passes(&ended, Duration::ZERO));
        drop(playing);
        assert!(!passes(&ended, LIMIT));
    }
}
