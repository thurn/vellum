// Generated from the card store by `just card header`: notes go below the end marker.
//! Inspiring Cleric {2}{W}
//! Creature — Vampire Cleric, 3/2
//!
//! When this creature enters, you gain 4 life.
// End of the generated card header.
// Phase draft bcf6c5a63611: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InspiringCleric
    .abilities(&[when_enters(&gain_life(you(), 4))])
    .card();
