// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorfin Hunter {U}{R}
//! Creature — Merfolk Goblin, 1/1
//!
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread a49f7d7f3168, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorfinHunter
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
