// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Cat {3}
//! Artifact Creature — Cat, 3/2
//!
//! When this creature enters, scry 1.
// End of the generated card header.
// Phase draft cc16f44b52c1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromeCat
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
