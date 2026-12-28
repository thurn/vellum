// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromeshell Crab {4}{U}
//! Creature — Crab Beast, 3/3
//!
//! Morph {4}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, you may exchange control of target creature you control
//! and target creature an opponent controls.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromeshellCrab
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ])
        .effect(&may(you(), &exchange_control(nth_target(0), nth_target(1))))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
