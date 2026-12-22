// Generated from the card store by `just card header`: notes go below the end marker.
//! Nova Cleric {W}
//! Creature — Human Cleric, 1/2
//!
//! {2}{W}, {T}, Sacrifice this creature: Destroy all enchantments.
// End of the generated card header.
// Phase draft 39a61ebc9138: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NovaCleric
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .card();
