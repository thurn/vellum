// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse Drake {3}{U}
//! Creature — Drake, 1/3
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 290df9ab2850: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuseDrake
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
