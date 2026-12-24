// Generated from the card store by `just card header`: notes go below the end marker.
//! Footlight Fiend {B/R}
//! Creature — Devil, 1/1
//!
//! When this creature dies, it deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9497d1dae34f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FootlightFiend
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
