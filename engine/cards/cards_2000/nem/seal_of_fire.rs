// Generated from the card store by `just card header`: notes go below the end marker.
//! Seal of Fire {R}
//! Enchantment
//!
//! Sacrifice this enchantment: It deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread f7419c305c68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SealOfFire
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
