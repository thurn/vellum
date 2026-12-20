// Generated from the card store by `just card header`: notes go below the end marker.
//! Merfolk Traders {1}{U}
//! Creature — Merfolk, 1/2
//!
//! When this creature enters, draw a card, then discard a card.
// End of the generated card header.
// Phase draft 5d985f502de0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerfolkTraders
    .abilities(&[when_enters(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .card();
