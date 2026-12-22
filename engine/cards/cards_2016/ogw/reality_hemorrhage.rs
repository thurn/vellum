// Generated from the card store by `just card header`: notes go below the end marker.
//! Reality Hemorrhage {1}{R}
//! Instant
//!
//! Devoid (This card has no color.)
//! Reality Hemorrhage deals 2 damage to any target.
// End of the generated card header.
// Phase draft 2f99a5d840f8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RealityHemorrhage
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
