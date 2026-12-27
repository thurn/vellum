// Generated from the card store by `just card header`: notes go below the end marker.
//! Clone Legion {7}{U}{U}
//! Sorcery
//!
//! For each creature target player controls, create a token that's a copy of that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloneLegion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&create_copy(
            you(),
            permanents_controlled_by(&target_player(), creature()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
