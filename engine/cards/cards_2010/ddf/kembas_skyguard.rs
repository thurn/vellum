// Generated from the card store by `just card header`: notes go below the end marker.
//! Kemba's Skyguard {1}{W}{W}
//! Creature — Cat Knight, 2/2
//!
//! Flying
//! When this creature enters, you gain 2 life.
// End of the generated card header.
// Phase draft d03871368a55: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KembasSkyguard
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&gain_life(you(), 2))])
    .card();
