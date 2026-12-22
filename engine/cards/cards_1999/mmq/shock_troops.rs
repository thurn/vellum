// Generated from the card store by `just card header`: notes go below the end marker.
//! Shock Troops {3}{R}
//! Creature — Human Soldier, 2/2
//!
//! Sacrifice this creature: It deals 2 damage to any target.
// End of the generated card header.
// Phase draft 6da92f403c1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShockTroops
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
