// Generated from the card store by `just card header`: notes go below the end marker.
//! Cunning Sparkmage {2}{R}
//! Creature — Human Shaman, 0/1
//!
//! Haste
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9a84b140c8b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CunningSparkmage
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
