// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamekin Spitfire {1}{R}
//! Creature — Elemental Shaman, 1/1
//!
//! {3}{R}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 227e2a486a48: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamekinSpitfire
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}")))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
