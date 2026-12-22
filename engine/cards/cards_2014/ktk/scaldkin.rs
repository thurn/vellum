// Generated from the card store by `just card header`: notes go below the end marker.
//! Scaldkin {3}{U}
//! Creature — Elemental, 2/2
//!
//! Flying
//! {2}{R}, Sacrifice this creature: It deals 2 damage to any target.
// End of the generated card header.
// Phase draft c1fd23123875: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scaldkin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
