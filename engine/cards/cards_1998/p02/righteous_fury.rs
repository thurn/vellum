// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Fury {4}{W}{W}
//! Sorcery
//!
//! Destroy all tapped creatures. You gain 2 life for each creature destroyed this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousFury
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Tapped,
        ]))),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::DestroyedThisWay),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
