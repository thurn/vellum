// Generated from the card store by `just card header`: notes go below the end marker.
//! Springjaw Trap {1}
//! Artifact
//!
//! Flash
//! {4}, {T}, Sacrifice this artifact: It deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread b140a95b995a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringjawTrap
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
