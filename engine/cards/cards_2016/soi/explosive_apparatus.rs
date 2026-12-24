// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Apparatus {1}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: It deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread f79f766b334a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveApparatus
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
