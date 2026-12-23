// Generated from the card store by `just card header`: notes go below the end marker.
//! Shore Keeper {U}
//! Creature — Trilobite, 0/3
//!
//! {7}{U}, {T}, Sacrifice this creature: Draw three cards.
// End of the generated card header.
// Phase draft 35c0fce7d3d9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShoreKeeper
    .abilities(&[Ability::activated(Cost::of(
        mana("{7}{U}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&draw(you(), 3))])
    .card();
