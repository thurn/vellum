// Generated from the card store by `just card header`: notes go below the end marker.
//! Screeching Skaab {1}{U}
//! Creature — Zombie, 2/1
//!
//! When this creature enters, mill two cards.
// End of the generated card header.
// Phase draft 0957f1ea8950: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScreechingSkaab
    .abilities(&[when_enters(&mill(you(), 2))])
    .card();
