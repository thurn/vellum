// Generated from the card store by `just card header`: notes go below the end marker.
//! Springjaw Trap {1}
//! Artifact
//!
//! Flash
//! {4}, {T}, Sacrifice this artifact: It deals 3 damage to any target.
// End of the generated card header.
// Phase draft b140a95b995a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringjawTrap
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
