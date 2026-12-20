// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Stray {2}{G}
//! Creature — Cat, 1/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 74624c145c6e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GenerousStray
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
