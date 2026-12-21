// Generated from the card store by `just card header`: notes go below the end marker.
//! Willow-Wind {4}{U}
//! Creature — Elemental, 3/4
//!
//! Flying
//! When this creature enters, scry 2.
// End of the generated card header.
// Phase draft 929e3f3fe2e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillowWind
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&scry(you(), 2))])
    .card();
