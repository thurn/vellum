// Generated from the card store by `just card header`: notes go below the end marker.
//! Peace Strider {4}
//! Artifact Creature — Construct, 3/3
//!
//! When this creature enters, you gain 3 life.
// End of the generated card header.
// Phase draft e9b37b4b6831: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PeaceStrider
    .abilities(&[when_enters(&gain_life(you(), 3))])
    .card();
