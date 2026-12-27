// Generated from the card store by `just card header`: notes go below the end marker.
//! Magister Sphinx {4}{W}{U}{B}
//! Artifact Creature — Sphinx, 5/5
//!
//! Flying
//! When this creature enters, target player's life total becomes 10.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagisterSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&set_life(target_player(), Amount::Fixed(10)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
