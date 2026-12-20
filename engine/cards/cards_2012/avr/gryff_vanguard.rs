// Generated from the card store by `just card header`: notes go below the end marker.
//! Gryff Vanguard {4}{U}
//! Creature — Human Knight, 3/2
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft a3780ed2858d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GryffVanguard
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
