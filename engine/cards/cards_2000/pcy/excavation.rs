// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavation {1}{U}
//! Enchantment
//!
//! {1}, Sacrifice a land: Draw a card. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Excavation
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .any_player()
    .effect(&draw(you(), 1))])
    .card();
