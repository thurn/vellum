// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Magmutt {1}{R}
//! Creature — Elemental Dog, 2/2
//!
//! {T}: This creature deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft 6a5d61f668df: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasMagmutt
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(1))])
    .card();
