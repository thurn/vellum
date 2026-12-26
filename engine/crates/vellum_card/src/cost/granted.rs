//! What a cost asks that only a granted ability's cost does.

use super::{Cost, CostPart, kinds};

impl Cost {
    /// Whether its mana is the mana cost of the card with the ability ([`CostPart::ItsManaCost`]).
    #[inline]
    pub fn is_its_mana_cost(&self) -> bool {
        self.kinds & kinds::OTHER != 0 && self.parts.contains(&CostPart::ItsManaCost)
    }

    /// Whether a part exiles, taps, sacrifices or unattaches the permanent that granted the ability
    /// ([`CostPart::Granter`]).
    #[inline]
    pub fn takes_granter(&self) -> bool {
        self.kinds & kinds::OTHER != 0
            && (self.parts.iter()).any(|part| matches!(part, CostPart::Granter(_)))
    }
}
