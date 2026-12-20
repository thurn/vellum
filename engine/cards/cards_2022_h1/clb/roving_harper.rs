// Generated from the card store by `just card header`: notes go below the end marker.
//! Roving Harper {2}{W}
//! Creature — Elf Scout, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 995e4c7b1b3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RovingHarper
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
