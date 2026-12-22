// Generated from the card store by `just card header`: notes go below the end marker.
//! Mawcor {3}{U}{U}
//! Creature — Beast, 3/3
//!
//! Flying
//! {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft 191d5725f1c5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mawcor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
