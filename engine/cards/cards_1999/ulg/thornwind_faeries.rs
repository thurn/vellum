// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornwind Faeries {1}{U}{U}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 9ebb91b7a228: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornwindFaeries
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
