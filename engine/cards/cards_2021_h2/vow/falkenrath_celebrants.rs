// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Celebrants {4}{R}
//! Creature — Vampire, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature enters, create two Blood tokens. (They're artifacts with "{1}, {T}, Discard a
//! card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Phase draft f3503959f635: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::FalkenrathCelebrants
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&create_tokens(you(), &BLOOD, 2))])
    .card()
    .creating(&[&BLOOD]);
