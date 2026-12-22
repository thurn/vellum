// Generated from the card store by `just card header`: notes go below the end marker.
//! Spined Megalodon {5}{U}{U}
//! Creature — Shark, 5/7
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Whenever this creature attacks, scry 1. (Look at the top card of your library. You may put that
//! card on the bottom.)
// End of the generated card header.
// Phase draft 8c091cc37262: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinedMegalodon
    .keywords(Keywords::HEXPROOF)
    .abilities(&[whenever_attacks(&scry(you(), 1))])
    .card();
