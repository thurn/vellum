//! A match counts wins by seat, independently of the viewer and the game worker.

use vellum_engine::Outcome;
use vellum_protocol::match_play::{DeckSplit, MatchId, MatchPhase};

use super::MatchState;
use crate::{ReplayFile, Seat, SessionId, StartGame};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameResult {
    pub game: SessionId,
    pub seed: u64,
    pub chooser: Seat,
    pub outcome: Outcome,
}

impl MatchState {
    /// Registers the resolved opening lists. The opening seed stays fixed across sideboarding.
    pub fn new(id: MatchId, game: SessionId, opening: StartGame) -> Option<Self> {
        if opening.decks.len() != 2 || opening.format != crate::Format::CONSTRUCTED {
            return None;
        }
        let committed = std::array::from_fn(|i| DeckSplit {
            main: opening.decks[i].clone(),
            sideboard: opening.sideboards.get(i).cloned().unwrap_or_default(),
        });
        Some(Self {
            id,
            opening,
            game,
            game_number: 1,
            phase: MatchPhase::Playing,
            wins: [0; 2],
            results: Vec::new(),
            committed,
            submitted: [None, None],
        })
    }

    /// Game one uses the selected opening seed. Addition modulo 2^64 gives each later
    /// ordinal a distinct seed even if the opening seed is `u64::MAX`.
    pub fn game_seed(&self) -> u64 {
        self.opening
            .seed
            .wrapping_add(u64::from(self.game_number - 1))
    }

    /// Who chooses for the game following the last result. Game one uses its normal flip.
    /// [CR 103.1] says "the loser of the previous game chooses who takes the first turn".
    /// After a draw the same player chooses again, even if they chose to go second.
    ///
    /// [CR 103.1]: https://yawgatog.com/resources/magic-rules/#R1031
    pub fn next_chooser(&self) -> Option<Seat> {
        if self.phase == MatchPhase::Finished {
            return None;
        }
        let last = self.results.last()?;
        match last.outcome {
            Outcome::Win(Seat::P0) => Some(Seat::P1),
            Outcome::Win(_) => Some(Seat::P0),
            Outcome::Draw => Some(last.chooser),
            Outcome::Stalled(_) => None,
        }
    }

    /// Accepts a terminal result once. A stopped worker without an outcome supplies None.
    pub fn score(
        &mut self,
        game: SessionId,
        outcome: Option<Outcome>,
        replay: &ReplayFile,
    ) -> bool {
        if self.phase != MatchPhase::Playing || game != self.game || replay.seed != self.game_seed()
        {
            return false;
        }
        let Some(chooser @ (Seat::P0 | Seat::P1)) = replay.chooser.and_then(Seat::try_new) else {
            return false;
        };
        if self
            .next_chooser()
            .is_some_and(|expected| expected != chooser)
        {
            return false;
        }
        let Some(outcome) = outcome else { return false };
        let finished = match outcome {
            Outcome::Win(winner @ (Seat::P0 | Seat::P1)) => {
                let wins = &mut self.wins[winner.index()];
                *wins += 1;
                *wins == 2
            }
            Outcome::Draw => false,
            Outcome::Stalled(_) | Outcome::Win(_) => return false,
        };
        self.results.push(GameResult {
            game,
            seed: replay.seed,
            chooser,
            outcome,
        });
        self.phase = if finished {
            MatchPhase::Finished
        } else {
            MatchPhase::Sideboarding
        };
        true
    }

    /// Commits both validated lists for the new session. Session IDs increase on allocation.
    pub fn advance(&mut self, completed: SessionId, next: SessionId) -> bool {
        if self.phase != MatchPhase::Sideboarding || self.game != completed || next.0 <= completed.0
        {
            return false;
        }
        let Some(number) = self.game_number.checked_add(1) else {
            return false;
        };
        let [Some(first), Some(second)] = &self.submitted else {
            return false;
        };
        self.committed = [first.clone(), second.clone()];
        self.submitted = [None, None];
        self.game_number = number;
        self.game = next;
        self.phase = MatchPhase::Playing;
        true
    }
}
