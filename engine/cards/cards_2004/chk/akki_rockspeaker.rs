// Generated from the card store by `just card header`: notes go below the end marker.
//! Akki Rockspeaker {1}{R}
//! Creature — Goblin Shaman, 1/1
//!
//! When this creature enters, add {R}.
// End of the generated card header.
// Phase draft b613a87c71e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkkiRockspeaker
    .abilities(&[when_enters(&add_mana_of_kind(
        you(),
        ManaColor::Red,
        Amount::Fixed(1),
    ))])
    .card();
