// Generated from the card store by `just card header`: notes go below the end marker.
//! Aladdin's Ring {8}
//! Artifact
//!
//! {8}, {T}: This artifact deals 4 damage to any target.
// End of the generated card header.
// Phase draft 939e9c8de8ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AladdinsRing
    .abilities(
        &[Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4))],
    )
    .card();
