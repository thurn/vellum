// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Sparkmage {2}{R}
//! Creature — Human Shaman, 0/1
//!
//! Haste
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 9a84b140c8b5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningSparkmage
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
