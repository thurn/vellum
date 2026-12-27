// Generated from the card store by `just card header`: notes go below the end marker.
//! Zendikar Resurgent {5}{G}{G}
//! Enchantment
//!
//! Whenever you tap a land for mana, add one mana of any type that land produced. (The types of
//! mana are white, blue, black, red, green, and colorless.)
//! Whenever you cast a creature spell, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZendikarResurgent
    .abilities(&[
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(Filter::Types(Types::LAND)),
            Added::TypeProduced,
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
