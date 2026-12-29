//! State kept across game sessions of a two-seat match.

mod ownership;
pub use ownership::{OwnershipTransfer, SettledPools};

mod sideboards;
pub use sideboards::MatchSideboards;

mod scoring;

pub use scoring::GameResult;

use vellum_messages::Msg;
use vellum_protocol::match_play::{DeckSplit, MatchId, MatchPhase};
use vellum_protocol::{SessionError, SessionId};

use crate::{Sessions, StartGame};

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
    /// Time left on a hosted break at the last checkpoint. Solo breaks are untimed.
    pub remaining_ms: Option<u64>,
    pub submitted: [Option<DeckSplit>; 2],
}

impl Sessions {
    pub(crate) fn match_unavailable() -> SessionError {
        SessionError::Deck {
            reason: Msg::error_cause("Best of three is unavailable".to_owned()),
        }
    }
}
