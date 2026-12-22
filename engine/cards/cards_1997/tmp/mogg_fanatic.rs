// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Fanatic {R}
//! Creature — Goblin, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to any target.
// End of the generated card header.
// Phase draft b2cab58e9219: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoggFanatic
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
