// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl, Pit Fighter {4}{R}{R}
//! Legendary Creature — Human Barbarian, 6/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! {T}: Kamahl deals 3 damage to any target.
// End of the generated card header.
// Phase draft 6a378a9448d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamahlPitFighter
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .card();
