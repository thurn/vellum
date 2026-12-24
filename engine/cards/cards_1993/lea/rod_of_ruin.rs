// Generated from the card store by `just card header`: notes go below the end marker.
//! Rod of Ruin {4}
//! Artifact
//!
//! {3}, {T}: This artifact deals 1 damage to any target.
// End of the generated card header.
// Provisional (unread e2c7a2464478, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RodOfRuin
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))],
    )
    .card();
