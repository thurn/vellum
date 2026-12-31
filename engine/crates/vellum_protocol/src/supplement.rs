//! What a player brings to a game beside their deck: an Attraction deck and sticker sheets.
//!
//! Requests, rooms and saves name a printing by its set and collector number, since an index into
//! the catalog would mean another card after the catalog grows.

use serde::{Deserialize, Serialize};

use crate::match_play::CardCounts;

/// The two lists as a player submits them. Each entry is a count and a printing: `unf:218a` for
/// an Attraction, whose letter says which of its numbers are lit up, and `sunf:12` for a sheet.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SupplementLists {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub attractions: CardCounts,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sticker_sheets: CardCounts,
}

impl SupplementLists {
    pub fn is_empty(&self) -> bool {
        self.attractions.is_empty() && self.sticker_sheets.is_empty()
    }
}

/// What one seat of a game brings, as a save keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeatSupplement {
    #[serde(flatten)]
    pub lists: SupplementLists,
    /// What a limited player opened, from which `lists` was chosen. A constructed deck has none.
    /// Only the mode that dealt the cards sets it, never a player's request.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pool: Option<SupplementLists>,
}

impl SeatSupplement {
    pub fn is_empty(&self) -> bool {
        self.lists.is_empty() && self.pool.is_none()
    }
}
