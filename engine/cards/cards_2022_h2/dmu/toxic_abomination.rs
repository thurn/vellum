// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxic Abomination {1}{B}
//! Creature — Phyrexian Zombie, 3/2
//!
//! When this creature enters, you lose 2 life.
// End of the generated card header.
// Phase draft 6161f5718541: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToxicAbomination
    .abilities(&[when_enters(&lose_life(you(), 2))])
    .card();
