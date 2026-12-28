// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromatics {1}{R}
//! Instant
//!
//! Replicate {1}{R} (When you cast this spell, copy it for each time you paid its replicate cost.
//! You may choose new targets for the copies.)
//! Pyromatics deals 1 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Pyromatics
    .casting(&[CastingOption::Replicate {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
