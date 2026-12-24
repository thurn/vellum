// Generated from the card store by `just card header`: notes go below the end marker.
//! Roving Harper {2}{W}
//! Creature — Elf Scout, 2/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 995e4c7b1b3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RovingHarper
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
