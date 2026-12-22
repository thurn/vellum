// Generated from the card store by `just card header`: notes go below the end marker.
//! Fanatical Firebrand {R}
//! Creature — Goblin Pirate, 1/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! {T}, Sacrifice this creature: It deals 1 damage to any target.
// End of the generated card header.
// Phase draft 43acaa0d0544: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FanaticalFirebrand
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
