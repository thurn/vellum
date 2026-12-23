// Generated from the card store by `just card header`: notes go below the end marker.
//! Munitions Enthusiast {1}{R}
//! Creature — Klingon Warrior, 3/2
//!
//! Trample
//! When this creature dies, it deals 1 damage to any target.
// End of the generated card header.
// Phase draft 23a713258c08: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MunitionsEnthusiast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
