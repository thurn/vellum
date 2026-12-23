// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Picker {1}{R}
//! Creature — Goblin, 2/2
//!
//! {R}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Phase draft 6a731ebe20ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinPicker
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&draw(you(), 1))])
    .card();
