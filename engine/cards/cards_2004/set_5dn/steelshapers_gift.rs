// Generated from the card store by `just card header`: notes go below the end marker.
//! Steelshaper's Gift {W}
//! Sorcery
//!
//! Search your library for an Equipment card, reveal that card, put it into your hand, then
//! shuffle.
// End of the generated card header.
// Provisional (unread a1ce43c282a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteelshapersGift
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Subtype(Subtype::Equipment),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
