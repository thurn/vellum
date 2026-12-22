// Generated from the card store by `just card header`: notes go below the end marker.
//! Jawbone Duelist {1}{W}
//! Creature — Phyrexian Soldier, 1/1
//!
//! Double strike
//! Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// End of the generated card header.
// Phase draft cc1d53b60005: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JawboneDuelist
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::toxic(1)])
    .card();
