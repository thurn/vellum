// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarled Professor {2}{G}{G}
//! Creature — Treefolk Druid, 5/4
//!
//! Trample
//! When this creature enters, learn. (You may reveal a Lesson card you own from outside the game
//! and put it into your hand, or discard a card to draw a card.)
// End of the generated card header.
// Phase draft be158bd03795: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarledProfessor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&learn())])
    .card();
