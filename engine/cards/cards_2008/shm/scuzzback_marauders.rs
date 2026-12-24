// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuzzback Marauders {4}{R/G}
//! Creature — Goblin Warrior, 5/2
//!
//! Trample
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread d15148b7ca12, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuzzbackMarauders
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::persist()])
    .card();
