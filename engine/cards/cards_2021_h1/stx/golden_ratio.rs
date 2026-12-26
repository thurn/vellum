// Generated from the card store by `just card header`: notes go below the end marker.
//! Golden Ratio {1}{G}{U}
//! Sorcery
//!
//! Draw a card for each different power among creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoldenRatio
    .abilities(&[Ability::spell().effect(&Effect::Draw {
        player: you(),
        count: Amount::Distinct(
            Quality::Power,
            &permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
