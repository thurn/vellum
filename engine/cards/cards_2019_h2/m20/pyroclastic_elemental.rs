// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyroclastic Elemental {3}{R}{R}
//! Creature — Elemental, 5/4
//!
//! {1}{R}{R}: This creature deals 1 damage to target player.
// End of the generated card header.
// Phase draft 8219737b3104: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyroclasticElemental
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}{R}")))
        .target(&TargetSpec::player())
        .effect(&deal_damage_to(target_player(), 1))])
    .card();
