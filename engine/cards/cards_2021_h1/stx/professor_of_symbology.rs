// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor of Symbology {1}{W}
//! Creature — Kor Cleric, 2/1
//!
//! When this creature enters, learn. (You may reveal a Lesson card you own from outside the game
//! and put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Phase draft f4af80725899: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfessorOfSymbology
    .abilities(&[when_enters(&learn())])
    .card();
