// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant Scroll {1}{U}
//! Sorcery
//!
//! Search your library for a blue instant card, reveal that card, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 99d0d618dcd1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerchantScroll
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::All(&[Filter::Types(Types::INSTANT), Filter::Colors(Colors::BLUE)]),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
