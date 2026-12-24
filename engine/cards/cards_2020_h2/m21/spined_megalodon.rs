// Generated from the card store by `just card header`: notes go below the end marker.
//! Spined Megalodon {5}{U}{U}
//! Creature — Shark, 5/7
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Whenever this creature attacks, scry 1. (Look at the top card of your library. You may put that
//! card on the bottom.)
// End of the generated card header.
// Provisional (unread 8c091cc37262, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinedMegalodon
    .keywords(Keywords::HEXPROOF)
    .abilities(&[whenever_attacks(&scry(you(), 1))])
    .card();
