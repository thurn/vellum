// Generated from the card store by `just card header`: notes go below the end marker.
//! Lothlórien Lookout {1}{G}
//! Creature — Elf Scout, 1/3
//!
//! Whenever this creature attacks, scry 1.
// End of the generated card header.
// Phase draft fc9502682c57: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LothlorienLookout
    .abilities(&[whenever_attacks(&scry(you(), 1))])
    .card();
