// Generated from the card store by `just card header`: notes go below the end marker.
//! Shore Keeper {U}
//! Creature — Trilobite, 0/3
//!
//! {7}{U}, {T}, Sacrifice this creature: Draw three cards.
// End of the generated card header.
// Provisional (unread 35c0fce7d3d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShoreKeeper
    .abilities(&[Ability::activated(Cost::of(
        mana("{7}{U}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&draw(you(), 3))])
    .card();
