// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparkmage Apprentice {1}{R}
//! Creature — Human Wizard, 1/1
//!
//! When this creature enters, it deals 1 damage to any target.
// End of the generated card header.
// Phase draft 75ad8d219cef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkmageApprentice
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
