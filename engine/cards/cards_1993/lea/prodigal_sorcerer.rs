// Generated from the card store by `just card header`: notes go below the end marker.
//! Prodigal Sorcerer {2}{U}
//! Creature — Human Wizard Sorcerer, 1/1
//!
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 9a0a4b37ac0f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProdigalSorcerer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
