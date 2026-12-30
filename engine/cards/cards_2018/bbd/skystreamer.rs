// Generated from the card store by `just card header`: notes go below the end marker.
//! Skystreamer {4}{W}
//! Creature — Griffin, 3/2
//!
//! Assist (Another player can pay up to {4} of this spell's cost.)
//! Flying
//! When this creature enters, target player gains 4 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skystreamer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&gain_life(target_player(), 4))])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
