// Generated from the card store by `just card header`: notes go below the end marker.
//! Alaborn Zealot {W}
//! Creature — Human Soldier, 1/1
//!
//! When this creature blocks a creature, destroy both creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlabornZealot
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&destroy(Objects::And(&this(), &Objects::TriggeredOn))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
