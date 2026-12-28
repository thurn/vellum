// Generated from the card store by `just card header`: notes go below the end marker.
//! Early Harvest {1}{G}{G}
//! Instant
//!
//! Target player untaps all basic lands they control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarlyHarvest
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Untap(permanents_controlled_by(
            &target_player(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
        )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
