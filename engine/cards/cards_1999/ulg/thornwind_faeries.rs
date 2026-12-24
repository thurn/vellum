// Generated from the card store by `just card header`: notes go below the end marker.
//! Thornwind Faeries {1}{U}{U}
//! Creature — Faerie, 1/1
//!
//! Flying
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9ebb91b7a228, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThornwindFaeries
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
