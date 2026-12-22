// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune-Scarred Demon {5}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! When this creature enters, search your library for a card, put it into your hand, then shuffle.
// End of the generated card header.
// Phase draft f8d47bbc5780: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneScarredDemon
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&search(you(), Filter::Any, Found::ItToHand))])
    .card();
