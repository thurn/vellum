// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Apparatus {1}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: It deals 2 damage to any target.
// End of the generated card header.
// Phase draft f79f766b334a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveApparatus
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
