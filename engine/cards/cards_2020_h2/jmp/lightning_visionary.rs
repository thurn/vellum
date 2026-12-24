// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Visionary {1}{R}
//! Creature — Minotaur Shaman, 2/1
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 6f01c0ab4bb3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningVisionary
    .abilities(&[Ability::prowess()])
    .card();
