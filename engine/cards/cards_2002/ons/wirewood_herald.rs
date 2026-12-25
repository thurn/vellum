// Generated from the card store by `just card header`: notes go below the end marker.
//! Wirewood Herald {1}{G}
//! Creature — Elf, 1/1
//!
//! When this creature dies, you may search your library for an Elf card, reveal that card, put it
//! into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread d84883b20067, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WirewoodHerald
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &search(you(), Filter::Subtype(Subtype::Elf), Found::RevealToHand),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
