// Generated from the card store by `just card header`: notes go below the end marker.
//! Pond Prophet {G/U}{G/U}
//! Creature — Frog Advisor, 1/1
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft 11af0d78a7b7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PondProphet
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
