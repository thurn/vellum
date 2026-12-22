// Generated from the card store by `just card header`: notes go below the end marker.
//! Nebula Dragon {6}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature enters, it deals 3 damage to any target.
// End of the generated card header.
// Phase draft 0b15e694597e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NebulaDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
