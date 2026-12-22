// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning-Core Excavator {1}
//! Artifact Creature — Golem, 0/3
//!
//! {5}, {T}, Sacrifice this creature: It deals 3 damage to any target.
// End of the generated card header.
// Phase draft b994ed47f295: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningCoreExcavator
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
