// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor of Symbology {1}{W}
//! Creature — Kor Cleric, 2/1
//!
//! When this creature enters, learn. (You may reveal a Lesson card you own from outside the game
//! and put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread f4af80725899, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProfessorOfSymbology
    .abilities(&[when_enters(&learn())])
    .card();
