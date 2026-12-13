//! The progress of a tournament's games for Ignite's hang monitor ([`crate::progress`]). Every
//! worker starts a game at once, and a four-seat Commander game under a searching agent can
//! run for more than an hour, so a line written only when a game finishes leaves the run looking
//! stuck. A line is written when any running game starts a turn and when a game finishes, such
//! as "game 3 of 20 finished; game 7 at turn 41, game 9 at turn 12".

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Mutex;

/// The tournament's games: the results of those finished and the turn of each one running.
pub(crate) struct Running<T> {
    games: usize,
    state: Mutex<State<T>>,
}

struct State<T> {
    finished: Vec<T>,
    /// The turn of each running game, by its index among the tournament's games.
    turns: BTreeMap<usize, u16>,
}

impl<T> Running<T> {
    /// A tournament of `games` games, none started.
    pub(crate) fn new(games: usize) -> Self {
        Self {
            games,
            state: Mutex::new(State {
                finished: Vec::with_capacity(games),
                turns: BTreeMap::new(),
            }),
        }
    }

    /// Records that game `game` (counted from 0) started turn `turn`.
    pub(crate) fn turn(&self, game: usize, turn: u16) {
        let mut state = self.state.lock().unwrap();
        state.turns.insert(game, turn);
        self.report(&state);
    }

    /// Records that game `game` ended, finished or failed.
    pub(crate) fn end(&self, game: usize) {
        self.state.lock().unwrap().turns.remove(&game);
    }

    /// Records a finished game's result.
    pub(crate) fn finish(&self, result: T) {
        let mut state = self.state.lock().unwrap();
        state.finished.push(result);
        self.report(&state);
    }

    /// The results of the games that finished, in the order they finished.
    pub(crate) fn into_results(self) -> Vec<T> {
        self.state.into_inner().unwrap().finished
    }

    fn report(&self, state: &State<T>) {
        let mut line = format!("game {} of {} finished", state.finished.len(), self.games);
        for (i, (game, turn)) in state.turns.iter().enumerate() {
            let _ = write!(
                line,
                "{}game {} at turn {turn}",
                if i == 0 { "; " } else { ", " },
                game + 1
            );
        }
        crate::progress::report(&line);
    }
}
