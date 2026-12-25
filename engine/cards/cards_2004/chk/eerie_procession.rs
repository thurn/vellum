// Generated from the card store by `just card header`: notes go below the end marker.
//! Eerie Procession {2}{U}
//! Sorcery — Arcane
//!
//! Search your library for an Arcane card, reveal that card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 8bc16454a55a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EerieProcession
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Subtype(Subtype::Arcane),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
