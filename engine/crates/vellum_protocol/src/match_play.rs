//! Shared declarations for a two-seat match and its sideboard break.

use serde::{Deserialize, Serialize};
use vellum_messages::Msg;

use crate::SessionError;
use crate::protocol::{OutcomeView, Side};

/// The match format. Best of three ends when a player wins twice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MatchLength {
    #[default]
    One,
    BestOfThree,
}

impl MatchLength {
    pub fn is_one(&self) -> bool {
        *self == Self::One
    }
}

/// The choice the host advertises before guests ready their seats.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchOptions {
    #[serde(default, skip_serializing_if = "MatchLength::is_one")]
    pub match_length: MatchLength,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub ante: bool,
}

impl MatchOptions {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Identifies a match across successive game sessions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MatchId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MatchPhase {
    Playing,
    Sideboarding,
    Finished,
}

/// Entries are (count, canonical card name), as in a registered deck.
pub type CardCounts = Vec<(u8, String)>;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckSplit {
    pub main: CardCounts,
    pub sideboard: CardCounts,
}

/// A change to the registered pool for this match, relative to the viewer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum MatchChange {
    OwnershipTransfer {
        name: String,
        from: Side,
        to: Side,
    },
    /// Basic additions are visible only to the seat that added them.
    BasicLandsAdded {
        side: Side,
        cards: CardCounts,
    },
}

/// Totals indexed by the two sides as the viewer sees them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchWins {
    pub you: u8,
    pub opponent: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchReadiness {
    pub you: bool,
    pub opponent: bool,
}

/// The constraints that apply when the viewer submits a split.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SideboardConstraints {
    pub min_main: u16,
    pub max_sideboard: u16,
    /// How many basic lands this seat must add to its post-settlement pool.
    pub basic_land_deficit: u16,
}

/// The private part of a sideboard break, for this viewer alone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SideboardView {
    pub opening: DeckSplit,
    pub constraints: SideboardConstraints,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<DeckSplit>,
}

/// Match information attached to the current or just-ended game's view.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchView {
    pub match_id: MatchId,
    pub game_number: u32,
    pub wins: MatchWins,
    pub phase: MatchPhase,
    pub readiness: MatchReadiness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_result: Option<OutcomeView>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<MatchChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sideboard: Option<SideboardView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_ms: Option<u64>,
}

/// A submitted split is acknowledged only after it is locked for that seat.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SideboardAccepted {
    pub match_id: MatchId,
    pub completed_game: u32,
    pub locked: DeckSplit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SideboardError {
    Unavailable,
    Session { error: SessionError },
    StaleMatch,
    StaleGame,
    NotSideboarding,
    AlreadySubmitted,
    InvalidCount { name: String },
    OutsidePool { name: String },
    MainTooSmall { minimum: u16 },
    SideboardTooLarge { maximum: u16 },
    InvalidBasicLands { required: u16 },
    Undealable { reason: Msg },
}

pub type SideboardReply = Result<SideboardAccepted, SideboardError>;
