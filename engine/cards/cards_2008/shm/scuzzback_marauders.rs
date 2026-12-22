// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuzzback Marauders {4}{R/G}
//! Creature — Goblin Warrior, 5/2
//!
//! Trample
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Phase draft d15148b7ca12: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScuzzbackMarauders
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::persist()])
    .card();
