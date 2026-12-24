// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarled Professor {2}{G}{G}
//! Creature — Treefolk Druid, 5/4
//!
//! Trample
//! When this creature enters, learn. (You may reveal a Lesson card you own from outside the game
//! and put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread be158bd03795, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarledProfessor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&learn())])
    .card();
