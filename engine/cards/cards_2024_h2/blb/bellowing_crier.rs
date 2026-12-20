// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Crier {1}{U}
//! Creature — Frog Advisor, 2/1
//!
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 9310675840e7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BellowingCrier
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
