// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Swallower {3}{U}{U}
//! Creature — Leviathan, 8/8
//!
//! Flying
//! When this creature enters, target opponent gains control of all other permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkySwallower
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&const { TargetSpec::opponent() })
        .effect(&modify(
            Objects::Other(&permanents(Filter::Whose(&Players::You))),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
