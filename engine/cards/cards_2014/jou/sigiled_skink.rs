// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigiled Skink {1}{R}
//! Creature — Lizard, 2/1
//!
//! Whenever this creature attacks, scry 1. (Look at the top card of your library. You may put that
//! card on the bottom.)
// End of the generated card header.
// Provisional (unread 68d809d70d95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigiledSkink
    .abilities(&[whenever_attacks(&scry(you(), 1))])
    .card();
