// Generated from the card store by `just card header`: notes go below the end marker.
//! Library Larcenist {2}{U}
//! Creature — Merfolk Rogue, 1/2
//!
//! Whenever this creature attacks, draw a card.
// End of the generated card header.
// Provisional (unread 991cf17322fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LibraryLarcenist
    .abilities(&[whenever_attacks(&draw(you(), 1))])
    .card();
