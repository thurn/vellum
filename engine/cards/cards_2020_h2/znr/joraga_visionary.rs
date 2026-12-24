// Generated from the card store by `just card header`: notes go below the end marker.
//! Joraga Visionary {3}{G}
//! Creature — Elf Wizard, 3/2
//!
//! When this creature enters, draw a card.
// End of the generated card header.
// Provisional (unread 2cefc01f7592, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JoragaVisionary
    .abilities(&[when_enters(&draw(you(), 1))])
    .card();
