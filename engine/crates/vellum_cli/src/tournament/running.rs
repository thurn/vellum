//! The progress of a tournament's games for Ignite's hang monitor ([`crate::progress`]). Every
//! worker starts a game at once, and a four-seat Commander game under a searching agent can
//! run for more than an hour, so a line written only when a game finishes leaves the run looking
//! stuck. A line is written when any running game starts a turn, at most once a minute while a
//! long turn goes on, and when a game finishes, such as "game 3 of 20 finished; game 7 at turn 41
//! decision 1203, game 9 at turn 12 decision 240". In one acceptance run on a loaded machine, none
//! of four running four-seat games started a new turn for 45 minutes, so a line only at each new
//! turn left the run looking stuck. The decision count tells a slow turn from a hung one.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The least time between two lines written within the turns of running games.
const EVERY: Duration = Duration::from_secs(60);

/// The tournament's games: the results of those finished and the turn of each one running.
pub(crate) struct Running<T> {
    games: usize,
    state: Mutex<State<T>>,
}

struct State<T> {
    finished: Vec<T>,
    /// The turn and decisions so far of each running game, by its index among the tournament's
    /// games.
    turns: BTreeMap<usize, (u16, u32)>,
    /// When the last line was written.
    reported: Instant,
}

impl<T> Running<T> {
    /// A tournament of `games` games, none started.
    pub(crate) fn new(games: usize) -> Self {
        Self {
            games,
            state: Mutex::new(State {
                finished: Vec::with_capacity(games),
                turns: BTreeMap::new(),
                reported: Instant::now(),
            }),
        }
    }

    /// Records that game `game` (counted from 0) is making its `decisions`th decision, in turn
    /// `turn`. Writes a line when the game started a new turn, or when [`EVERY`] has passed
    /// since the last line.
    pub(crate) fn decision(&self, game: usize, turn: u16, decisions: u32) {
        let mut state = self.state.lock().unwrap();
        let previous = state.turns.insert(game, (turn, decisions));
        if previous.is_none_or(|(was, _)| was != turn) || state.reported.elapsed() >= EVERY {
            self.report(&mut state);
        }
    }

    /// Records that game `game` ended, finished or failed.
    pub(crate) fn end(&self, game: usize) {
        self.state.lock().unwrap().turns.remove(&game);
    }

    /// Records a finished game's result.
    pub(crate) fn finish(&self, result: T) {
        let mut state = self.state.lock().unwrap();
        state.finished.push(result);
        self.report(&mut state);
    }

    /// The results of the games that finished, in the order they finished.
    pub(crate) fn into_results(self) -> Vec<T> {
        self.state.into_inner().unwrap().finished
    }

    fn report(&self, state: &mut State<T>) {
        state.reported = Instant::now();
        let mut line = format!("game {} of {} finished", state.finished.len(), self.games);
        for (i, (game, (turn, decisions))) in state.turns.iter().enumerate() {
            let _ = write!(
                line,
                "{}game {} at turn {turn} decision {decisions}",
                if i == 0 { "; " } else { ", " },
                game + 1
            );
        }
        crate::progress::report(&line);
    }
}
