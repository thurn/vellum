// Generated from the card store by `just card header`: notes go below the end marker.
//! Theft of Dreams {2}{U}
//! Sorcery
//!
//! Draw a card for each tapped creature target opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheftOfDreams
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Count(&permanents_controlled_by(
                &target_player(),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            )),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
