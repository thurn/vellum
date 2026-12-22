// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitchburn Devils {4}{R}
//! Creature — Devil, 3/3
//!
//! When this creature dies, it deals 3 damage to any target.
// End of the generated card header.
// Phase draft 37817eda7a3a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitchburnDevils
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
