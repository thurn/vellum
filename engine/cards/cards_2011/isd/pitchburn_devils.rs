// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitchburn Devils {4}{R}
//! Creature — Devil, 3/3
//!
//! When this creature dies, it deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 37817eda7a3a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitchburnDevils
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
