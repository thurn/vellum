// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Scudder {2}{B}
//! Creature — Phyrexian Horror, 3/3
//!
//! Flying
//! When this creature enters, you lose 3 life.
// End of the generated card header.
// Phase draft ca3921d71978: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecrogenScudder
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&lose_life(you(), 3))])
    .card();
