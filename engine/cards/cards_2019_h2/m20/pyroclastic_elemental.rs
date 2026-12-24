// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyroclastic Elemental {3}{R}{R}
//! Creature — Elemental, 5/4
//!
//! {1}{R}{R}: This creature deals 1 damage to target player.
// End of the generated card header.
// Provisional (unread 8219737b3104, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyroclasticElemental
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}{R}")))
        .target(&TargetSpec::player())
        .effect(&deal_damage_to(target_player(), 1))])
    .card();
