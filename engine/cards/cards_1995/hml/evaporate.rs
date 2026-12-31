// Generated from the card store by `just card header`: notes go below the end marker.
//! Evaporate {2}{R}
//! Sorcery
//!
//! Evaporate deals 1 damage to each white and/or blue creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Evaporate
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            creature(),
            Filter::AnyOf(&[
                Filter::Colors(Colors::WHITE),
                Filter::Colors(Colors::BLUE),
            ]),
        ]))),
        amount: Amount::Fixed(1),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
