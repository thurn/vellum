// Generated from the card store by `just card header`: notes go below the end marker.
//! Nova Cleric {W}
//! Creature — Human Cleric, 1/2
//!
//! {2}{W}, {T}, Sacrifice this creature: Destroy all enchantments.
// End of the generated card header.
// Provisional (unread 39a61ebc9138, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovaCleric
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
