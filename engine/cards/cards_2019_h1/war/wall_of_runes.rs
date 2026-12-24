// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Runes {U}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! When this creature enters, scry 1. (Look at the top card of your library. You may put that card
//! on the bottom.)
// End of the generated card header.
// Provisional (unread 29d9b78a2e11, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfRunes
    .keywords(Keywords::DEFENDER)
    .abilities(&[when_enters(&scry(you(), 1))])
    .card();
