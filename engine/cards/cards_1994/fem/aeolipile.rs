// Generated from the card store by `just card header`: notes go below the end marker.
//! Aeolipile {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: It deals 2 damage to any target.
// End of the generated card header.
// Phase draft 0bbfea3e7bec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aeolipile
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
