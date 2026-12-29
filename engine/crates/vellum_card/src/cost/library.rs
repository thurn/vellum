//! The cards a cost takes from the top of its payer's library or graveyard.

use super::{Chosen, Cost, CostPart, Measure};
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Exile the top [kind of] card of your graveyard" ([`CostPart::ExileTopOfGraveyard`]).
    pub const fn exile_top_of_graveyard(filter: Filter) -> CostPart {
        CostPart::ExileTopOfGraveyard { count: 1, filter }
    }

    /// The cards that [`CostPart::ExileTopOfGraveyard`] takes, as a number of cards of a graveyard:
    /// which of them they are goes by their order there.
    pub const fn top_of_graveyard(&self) -> Option<Chosen> {
        if let CostPart::ExileTopOfGraveyard { count, filter } = *self {
            Some(Chosen {
                zone: Zone::Graveyard,
                filter,
                other: false,
                measure: Measure::Count(count),
            })
        } else {
            None
        }
    }
}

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
