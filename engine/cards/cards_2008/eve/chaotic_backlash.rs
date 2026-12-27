// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaotic Backlash {4}{R}
//! Instant
//!
//! Chaotic Backlash deals damage to target player equal to twice the number of white and/or blue
//! permanents they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaoticBacklash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::AnyOf(&[Filter::Colors(Colors::WHITE), Filter::Colors(Colors::BLUE)]),
                )),
            ),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
