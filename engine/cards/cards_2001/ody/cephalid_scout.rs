// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Scout {1}{U}
//! Creature — Octopus Wizard Scout, 1/1
//!
//! Flying
//! {2}{U}, Sacrifice a land: Draw a card.
// End of the generated card header.
// Provisional (unread 6258ce367eb5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidScout
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{U}"),
        &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    ))
    .effect(&draw(you(), 1))])
    .card();
