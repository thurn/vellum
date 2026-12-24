// Generated from the card store by `just card header`: notes go below the end marker.
//! Prodigal Sorcerer {2}{U}
//! Creature — Human Wizard Sorcerer, 1/1
//!
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 9a0a4b37ac0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProdigalSorcerer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
