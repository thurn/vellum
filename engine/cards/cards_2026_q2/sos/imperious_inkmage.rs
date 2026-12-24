// Generated from the card store by `just card header`: notes go below the end marker.
//! Imperious Inkmage {1}{W}{B}
//! Creature — Orc Warlock, 3/3
//!
//! Vigilance
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 8596e0a63125, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImperiousInkmage
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&surveil(you(), 2))])
    .card();
