// Generated from the card store by `just card header`: notes go below the end marker.
//! Rod of Ruin {4}
//! Artifact
//!
//! {3}, {T}: This artifact deals 1 damage to any target.
// End of the generated card header.
// Phase draft e2c7a2464478: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RodOfRuin
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))],
    )
    .card();
