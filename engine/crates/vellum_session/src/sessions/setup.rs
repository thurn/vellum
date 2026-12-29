//! A mode borrows the new game only until it hands the position to the session.

use vellum_engine::{CardTable, Choice, Seat};
use vellum_module::{Mode, Msg, SetupInput};
use vellum_protocol::{MatchLength, SessionId};

use super::{Game, SessionError, Sessions, StartGame, StartRequest};
use crate::fair::{self, Fairness};

impl Sessions {
    /// Start a solo game, taking the first legal option for unanswered setup questions.
    pub fn start_mode(
        &self,
        request: &StartRequest,
        mode: &Mode,
    ) -> Result<SessionId, SessionError> {
        self.start_mode_with_choices(request, mode, &mut |_, _, _| Choice::at(0))
    }

    /// Answer human setup questions synchronously before replacing the current game.
    pub fn start_mode_with_choices(
        &self,
        request: &StartRequest,
        mode: &Mode,
        answer: &mut dyn FnMut(Seat, &Msg, &[Msg]) -> Choice,
    ) -> Result<SessionId, SessionError> {
        with_deal(self.cards, request, mode, |start, input, selected| {
            self.start_seeded(&start, request.match_length, None, None, |game| {
                game.select_mode(selected)?;
                if let Some(prepare) = mode.prepare {
                    game.prepare_position(input, prepare, mode.policy, answer)?;
                }
                Ok(())
            })
        })
    }
}

impl Game {
    /// Deal a mode in memory and hand the completed position to the caller before play.
    pub fn from_mode_request(
        cards: &'static CardTable,
        request: &StartRequest,
        mode: &Mode,
        session: SessionId,
        answer: &mut dyn FnMut(Seat, &Msg, &[Msg]) -> Choice,
    ) -> Result<Self, SessionError> {
        if request.match_length == MatchLength::BestOfThree {
            return Err(Sessions::match_unavailable());
        }
        with_deal(cards, request, mode, |start, input, selected| {
            let mut game = Game::new(cards, &start, session)?;
            game.select_mode(selected)?;
            if let Some(prepare) = mode.prepare {
                game.prepare_position(input, prepare, mode.policy, answer)?;
            }
            Ok(game)
        })
    }
}

fn with_deal<T>(
    cards: &'static CardTable,
    request: &StartRequest,
    mode: &Mode,
    finish: impl FnOnce(
        StartGame,
        SetupInput<'_>,
        &vellum_protocol::SelectedMode,
    ) -> Result<T, SessionError>,
) -> Result<T, SessionError> {
    if request.match_length == MatchLength::BestOfThree && mode.prepare.is_some() {
        return Err(Sessions::match_unavailable());
    }
    StartGame::assigned_request(cards, mode, request, |mut start, mut input, selected| {
        if request.fair {
            start.seed = fair::fair_seed(cards, &start, Fairness::THIS_DEVICE)?;
            input.seed = start.seed;
        }
        finish(start, input, selected)
    })
}
