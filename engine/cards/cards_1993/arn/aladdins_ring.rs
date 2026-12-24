// Generated from the card store by `just card header`: notes go below the end marker.
//! Aladdin's Ring {8}
//! Artifact
//!
//! {8}, {T}: This artifact deals 4 damage to any target.
// End of the generated card header.
// Provisional (unread 939e9c8de8ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AladdinsRing
    .abilities(
        &[Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4))],
    )
    .card();
