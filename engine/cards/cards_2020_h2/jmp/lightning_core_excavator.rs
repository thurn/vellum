// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning-Core Excavator {1}
//! Artifact Creature — Golem, 0/3
//!
//! {5}, {T}, Sacrifice this creature: It deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread b994ed47f295, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningCoreExcavator
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
