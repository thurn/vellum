//! What a cost asks that few abilities' costs do: mana that the text works out, and what a granted
//! ability's cost asks.

use super::{Cost, CostPart, kinds};
use crate::Amount;

impl Cost {
    /// Whether its mana is the mana cost of the card with the ability ([`CostPart::ItsManaCost`]).
    #[inline]
    pub fn is_its_mana_cost(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.parts.contains(&CostPart::ItsManaCost)
    }

    /// Whether its mana is the mana cost of the card that it exiles
    /// ([`CostPart::PaidCardManaCost`]).
    #[inline]
    pub fn is_paid_card_mana_cost(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.parts.contains(&CostPart::PaidCardManaCost)
    }

    /// The amounts of generic mana that it asks for beside [`Cost::mana`]
    /// ([`CostPart::GenericMana`]).
    #[inline]
    pub fn generic_amounts(&self) -> impl Iterator<Item = &'static Amount> {
        let parts = if self.kinds & kinds::OTHER == 0 {
            &[]
        } else {
            self.parts
        };
        parts.iter().filter_map(|part| {
            if let CostPart::GenericMana(amount) = part {
                Some(*amount)
            } else {
                None
            }
        })
    }

    /// Whether a part exiles, taps, sacrifices or unattaches the permanent that granted the ability
    /// ([`CostPart::Granter`]).
    #[inline]
    pub fn takes_granter(&self) -> bool {
        self.kinds & kinds::OTHER != 0
            && (self.parts.iter()).any(|part| matches!(part, CostPart::Granter(_)))
    }
}
