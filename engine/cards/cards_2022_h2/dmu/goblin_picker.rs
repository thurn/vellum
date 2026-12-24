// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Picker {1}{R}
//! Creature — Goblin, 2/2
//!
//! {R}, {T}, Discard a card: Draw a card.
// End of the generated card header.
// Provisional (unread 6a731ebe20ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinPicker
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&draw(you(), 1))])
    .card();
