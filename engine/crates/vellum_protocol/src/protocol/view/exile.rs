//! What an exiled card's view says about why and how long it can be cast, and its label.

use serde::{Deserialize, Serialize};

/// Why an exiled card may be cast from exile, for the badge it wears there and in the hand fan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExileCastKind {
    /// Resolved as an Adventure (CR 716.3d).
    Adventure,
    /// Exiled by a warp delayed trigger (CR 702.185a).
    Warp,
    /// Airbent, so its owner may cast it for {2} (CR 701.65a).
    Airbend,
    /// Plotted, so its owner may cast it without paying its mana cost on a later turn
    /// (CR 702.170d).
    Plot,
}

/// What an exiled card became, for the label it wears in exile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExileStatus {
    /// A foretold card (CR 702.143a).
    Foretold,
}

/// How long an active casting permission on an exiled card lasts, for the inspector.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CastDuration {
    /// "Until end of turn" or "this turn" (`Duration::EndOfTurn`).
    EndOfTurn,
}
