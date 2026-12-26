// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya's Wrath {W}{W}{B}{B}
//! Sorcery
//!
//! Destroy all creatures. You gain life equal to the number of creatures you controlled that were
//! destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KayasWrath
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        Effect::GainLife {
            player: you(),
            amount: Amount::ThoseOf(Players::You),
        },
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
