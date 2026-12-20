// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Thunder-Thief {3}{U}
//! Creature — Turtle Rogue, 4/4
//!
//! Flash
//! This creature enters tapped.
// End of the generated card header.
// Phase draft 681bb7af7c8f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringThunderThief
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::ENTERS_TAPPED)])
    .card();
