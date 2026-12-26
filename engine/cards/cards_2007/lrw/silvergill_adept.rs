// Generated from the card store by `just card header`: notes go below the end marker.
//! Silvergill Adept {1}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! As an additional cost to cast this spell, reveal a Merfolk card from your hand or pay {3}.
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilvergillAdept
    .abilities(&[when_enters(&draw(you(), 1))])
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Merfolk))),
        Cost::mana(ManaCost::generic(3)),
    ])])
    .card();
