// Generated from the card store by `just card header`: notes go below the end marker.
//! Hagi Mob {4}{R}
//! Creature — Troll Berserker, 5/4
//!
//! Boast — {1}{R}: This creature deals 1 damage to any target. (Activate only if this creature
//! attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 5facee8a7cab, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HagiMob
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .boast()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
