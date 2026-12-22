// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Sorcerer {1}{R}{R}
//! Creature — Human Shaman Sorcerer, 1/1
//!
//! Haste
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 573cb36e46da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VulshokSorcerer
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
