// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Matron {2}{R}
//! Creature — Goblin, 1/1
//!
//! When this creature enters, you may search your library for a Goblin card, reveal that card, put
//! it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 97c429a8b992, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinMatron
    .abilities(&[when_enters(&may(
        you(),
        &search(you(), Filter::Subtype(Subtype::Goblin), Found::RevealToHand),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
