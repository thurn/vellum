// Generated from the card store by `just card header`: notes go below the end marker.
//! Viashino Fangtail {2}{R}{R}
//! Creature — Lizard Warrior, 3/3
//!
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 4bd369d4b607: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViashinoFangtail
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
