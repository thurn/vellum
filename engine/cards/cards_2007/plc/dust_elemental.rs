// Generated from the card store by `just card header`: notes go below the end marker.
//! Dust Elemental {2}{W}{W}
//! Creature — Elemental, 6/6
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Flying; fear (This creature can't be blocked except by artifact creatures and/or black
//! creatures.)
//! When this creature enters, return three creatures you control to their owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DustElemental
    .keywords(
        Keywords::FLASH
            .union(Keywords::FLYING)
            .union(Keywords::FEAR),
    )
    .abilities(&[when_enters(&sequence(&[
        choose_cards_among(you(), permanents(creature_you_control()), 3),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
