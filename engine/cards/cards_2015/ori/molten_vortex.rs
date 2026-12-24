// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Vortex {R}
//! Enchantment
//!
//! {R}, Discard a land card: This enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 1953309fb1ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenVortex
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::discard(Filter::Types(Types::LAND))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();
