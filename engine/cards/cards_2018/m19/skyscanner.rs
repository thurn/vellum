// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyscanner {3}
//! Artifact Creature — Thopter, 1/1
//!
//! Flying
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft e5bfe543df85: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skyscanner
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
