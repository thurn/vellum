// Generated from the card store by `just card header`: notes go below the end marker.
//! Delta Bloodflies {1}{B}
//! Creature — Insect, 1/2
//!
//! Flying
//! Whenever this creature attacks, if you control a creature with a counter on it, each opponent
//! loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeltaBloodflies
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&lose_life(Players::EachOpponent, 1)).only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
