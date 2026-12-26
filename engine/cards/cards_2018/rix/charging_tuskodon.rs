// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging Tuskodon {3}{R}{R}
//! Creature — Dinosaur, 4/4
//!
//! Trample
//! If this creature would deal combat damage to a player, it deals double that damage to that
//! player instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingTuskodon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::replacing(&damage_times(
        &const {
            DamageMatch {
                source: Filter::OneOf(&Objects::This),
                to: Some(Recipients::Players(Players::EachPlayer)),
                combat: Some(true),
            }
        },
        2,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
