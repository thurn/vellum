//! State kept across game sessions of a two-seat match.

mod ownership;
pub use ownership::{OwnershipTransfer, SettledPools};

mod sideboards;
pub use sideboards::MatchSideboards;

mod scoring;

pub use scoring::GameResult;

use vellum_messages::Msg;
use vellum_protocol::match_play::{DeckSplit, MatchId, MatchPhase, SideboardError, SideboardReply};
use vellum_protocol::{SessionError, SessionId};

use crate::ipc::SubmitSideboardRequest;
use crate::{Seat, Sessions, StartGame};

/// The opening deal is already resolved, so later games can reuse its format, seats and agents.
/// Seat-indexed fields use the table's absolute seat order.
#[derive(Clone, Debug)]
pub struct MatchState {
    pub id: MatchId,
    pub opening: StartGame,
    pub game: SessionId,
    pub game_number: u32,
    pub phase: MatchPhase,
    pub wins: [u8; 2],
    /// Completed games in order, including draws.
    pub results: Vec<GameResult>,
    /// Both drafts from the latest completed game, before either seat makes edits.
    pub settled: Option<SettledPools>,
    pub committed: [DeckSplit; 2],
    pub submitted: [Option<DeckSplit>; 2],
}

impl Sessions {
    /// Starts a match from an already resolved opening deal and returns its match and game IDs.
    pub fn start_match(&self, _opening: &StartGame) -> Result<(MatchId, SessionId), SessionError> {
        Err(Self::match_unavailable())
    }

    pub(crate) fn match_unavailable() -> SessionError {
        SessionError::Deck {
            reason: Msg::error_cause("Best of three is unavailable".to_owned()),
        }
    }

    /// Submits for the local seat.
    pub fn submit_sideboard(&self, _request: &SubmitSideboardRequest) -> SideboardReply {
        Err(SideboardError::Unavailable)
    }

    /// Submits for the seat identified by the host from the caller's connection.
    pub fn submit_sideboard_as(
        &self,
        _seat: Seat,
        _request: &SubmitSideboardRequest,
    ) -> SideboardReply {
        Err(SideboardError::Unavailable)
    }
}
