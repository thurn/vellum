// Generated from the card store by `just card header`: notes go below the end marker.
//! Welkin Hawk {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying
//! When this creature dies, you may search your library for a card named Welkin Hawk, reveal that
//! card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread f48d84dd361b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WelkinHawk
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &search(you(), Filter::Named("Welkin Hawk"), Found::RevealToHand),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Card)),
        (3, Reference::It),
    ])])
    .card();
