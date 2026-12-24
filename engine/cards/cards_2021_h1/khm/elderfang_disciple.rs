// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderfang Disciple {1}{B}
//! Creature — Elf Cleric, 1/1
//!
//! When this creature enters, each opponent discards a card.
// End of the generated card header.
// Phase draft 988c28f49293: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderfangDisciple
    .abilities(&[when_enters(&discard(each_opponent(), 1))])
    .card();
