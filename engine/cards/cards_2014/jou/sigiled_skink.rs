// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigiled Skink {1}{R}
//! Creature — Lizard, 2/1
//!
//! Whenever this creature attacks, scry 1. (Look at the top card of your library. You may put that
//! card on the bottom.)
// End of the generated card header.
// Phase draft 68d809d70d95: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigiledSkink
    .abilities(&[whenever_attacks(&scry(you(), 1))])
    .card();
