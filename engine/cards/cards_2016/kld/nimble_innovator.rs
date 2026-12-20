// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Innovator {3}{U}
//! Creature — Vedalken Artificer, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft c9d6b1a4fae4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbleInnovator
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
