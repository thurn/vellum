// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawning Angel {4}{W}
//! Creature — Angel, 3/2
//!
//! Flying
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft 4899c199977b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawningAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
