// Generated from the card store by `just card header`: notes go below the end marker.
//! Ori, Plate Stacker {5}{W}{W}
//! Legendary Creature — Dwarf Bard, 3/3
//!
//! When Ori enters, destroy all artifacts and enchantments your opponents control. You gain 1 life
//! for each permanent destroyed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriPlateStacker
    .abilities(&[when_enters(&sequence(&[
        destroy(permanents(Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ]),
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ]))),
        Effect::GainLife {
            player: you(),
            amount: Amount::DestroyedThisWay,
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
