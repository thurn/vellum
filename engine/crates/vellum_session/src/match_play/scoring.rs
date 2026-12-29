//! A match counts wins by seat, independently of the viewer and the game worker.

use vellum_engine::Outcome;
use vellum_protocol::match_play::{CardCounts, DeckSplit, MatchId, MatchPhase};

use super::{MatchState, OwnershipTransfer, SettledPools};
use crate::{ReplayFile, Seat, SessionId, StartGame};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameResult {
    pub game: SessionId,
    pub seed: u64,
    pub chooser: Seat,
    pub outcome: Outcome,
    pub transfers: Vec<OwnershipTransfer>,
    /// Match-only basics accepted at the break following this result, by absolute seat.
    pub basic_additions: [CardCounts; 2],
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
            settled: None,
            committed,
            remaining_ms: None,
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

    /// Scores a result without a board. For a live game use [`Self::finish_game`] instead
    /// so the score and the ownership changes are recorded together.
    pub fn score(
        &mut self,
        game: SessionId,
        outcome: Option<Outcome>,
        replay: &ReplayFile,
    ) -> bool {
        let Some(result) = self.result(game, outcome, replay) else {
            return false;
        };
        self.record(result, None);
        true
    }

    pub(super) fn result(
        &self,
        game: SessionId,
        outcome: Option<Outcome>,
        replay: &ReplayFile,
    ) -> Option<GameResult> {
        if self.phase != MatchPhase::Playing || game != self.game || replay.seed != self.game_seed()
        {
            return None;
        }
        let Some(chooser @ (Seat::P0 | Seat::P1)) = replay.chooser.and_then(Seat::try_new) else {
            return None;
        };
        if self
            .next_chooser()
            .is_some_and(|expected| expected != chooser)
        {
            return None;
        }
        let outcome = outcome?;
        if !matches!(outcome, Outcome::Win(Seat::P0 | Seat::P1) | Outcome::Draw) {
            return None;
        }
        Some(GameResult {
            game,
            seed: replay.seed,
            chooser,
            outcome,
            transfers: Vec::new(),
            basic_additions: Default::default(),
        })
    }

    pub(super) fn phase_after(&self, outcome: Outcome) -> MatchPhase {
        if matches!(outcome, Outcome::Win(seat) if self.wins[seat.index()] == 1) {
            MatchPhase::Finished
        } else {
            MatchPhase::Sideboarding
        }
    }

    pub(super) fn record(&mut self, result: GameResult, settled: Option<SettledPools>) {
        self.phase = self.phase_after(result.outcome);
        self.settled = settled;
        if let Outcome::Win(winner) = result.outcome {
            self.wins[winner.index()] += 1;
        }
        self.results.push(result);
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
        self.remaining_ms = None;
        self.submitted = [None, None];
        self.game_number = number;
        self.game = next;
        self.phase = MatchPhase::Playing;
        true
    }
}
