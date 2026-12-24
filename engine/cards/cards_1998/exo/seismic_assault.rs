// Generated from the card store by `just card header`: notes go below the end marker.
//! Seismic Assault {R}{R}{R}
//! Enchantment
//!
//! Discard a land card: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread bd9ca8b2a1df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeismicAssault
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::LAND,
        ))]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card();
