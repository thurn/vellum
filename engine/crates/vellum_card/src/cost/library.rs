//! The cards a cost takes from the top of its payer's library.

use super::{Cost, CostPart};

impl Cost {
    /// The cards it mills from its payer's library ([`CostPart::Mill`]), if it mills any.
    #[inline]
    pub fn mills(&self) -> Option<u8> {
        if !self.pays_player_resources_or_chooses() {
            return None;
        }
        self.parts.iter().find_map(|part| {
            if let CostPart::Mill(n) = part {
                Some(*n)
            } else {
                None
            }
        })
    }

    /// How many cards it exiles from the top of its payer's library ([`CostPart::ExileTop`]), if
    /// it exiles any.
    #[inline]
    pub fn exiles_top(&self) -> Option<u8> {
        if !self.pays_player_resources_or_chooses() {
            return None;
        }
        self.parts.iter().find_map(|part| {
            if let CostPart::ExileTop(n) = part {
                Some(*n)
            } else {
                None
            }
        })
    }
}
