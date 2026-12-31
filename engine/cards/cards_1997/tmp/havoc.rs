// Generated from the card store by `just card header`: notes go below the end marker.
//! Havoc {1}{R}
//! Enchantment
//!
//! Whenever an opponent casts a white spell, they lose 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Havoc
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Colors(Colors::WHITE),
    ))
    .effect(&lose_life(that_player(), 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
