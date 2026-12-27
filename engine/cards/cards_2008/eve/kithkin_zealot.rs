// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Zealot {1}{W}
//! Creature — Kithkin Cleric, 1/3
//!
//! When this creature enters, you gain 1 life for each black and/or red permanent target opponent
//! controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KithkinZealot
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents_controlled_by(
                &target_player(),
                Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::RED)]),
            )),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
