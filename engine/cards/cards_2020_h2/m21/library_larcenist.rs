// Generated from the card store by `just card header`: notes go below the end marker.
//! Library Larcenist {2}{U}
//! Creature — Merfolk Rogue, 1/2
//!
//! Whenever this creature attacks, draw a card.
// End of the generated card header.
// Phase draft 991cf17322fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LibraryLarcenist
    .abilities(&[whenever_attacks(&draw(you(), 1))])
    .card();
