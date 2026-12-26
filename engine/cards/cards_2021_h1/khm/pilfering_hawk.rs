// Generated from the card store by `just card header`: notes go below the end marker.
//! Pilfering Hawk {1}{U}
//! Snow Creature — Bird, 1/2
//!
//! Flying
//! {S}, {T}: Draw a card, then discard a card. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PilferingHawk
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{S}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
