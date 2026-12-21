// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Runes {U}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! When this creature enters, scry 1. (Look at the top card of your library. You may put that card
//! on the bottom.)
// End of the generated card header.
// Phase draft 29d9b78a2e11: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfRunes
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
