// Generated from the card store by `just card header`: notes go below the end marker.
//! Mawcor {3}{U}{U}
//! Creature — Beast, 3/3
//!
//! Flying
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread 191d5725f1c5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mawcor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
