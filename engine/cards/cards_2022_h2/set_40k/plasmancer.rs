// Generated from the card store by `just card header`: notes go below the end marker.
//! Plasmancer {2}{B}{B}
//! Artifact Creature — Necron Wizard, 3/3
//!
//! Flying
//! Dynastic Advisor — When this creature enters, search your library for a basic Swamp card, reveal
//! it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 8fef34ebbc00, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plasmancer
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&search(
        you(),
        Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Dynastic Advisor")])
    .card();
