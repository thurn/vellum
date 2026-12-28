// Generated from the card store by `just card header`: notes go below the end marker.
//! Hell-Bent Raider {1}{R}{R}
//! Creature — Human Barbarian, 2/2
//!
//! First strike, haste
//! Discard a card at random: This creature gains protection from white until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellBentRaider
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard_at_random(1)])).effect(&modify(
            this(),
            &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
