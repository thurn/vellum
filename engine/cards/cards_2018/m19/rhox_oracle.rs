// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhox Oracle {4}{G}
//! Creature — Rhino Monk, 4/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Phase draft ae083b45d9d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RhoxOracle
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
