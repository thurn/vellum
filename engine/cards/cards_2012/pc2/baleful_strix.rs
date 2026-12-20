// Generated from the card store by `just card header`: notes go below the end marker.
//! Baleful Strix {U}{B}
//! Artifact Creature — Bird, 1/1
//!
//! Flying, deathtouch
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 2aeb2f64d5b8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefulStrix
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
