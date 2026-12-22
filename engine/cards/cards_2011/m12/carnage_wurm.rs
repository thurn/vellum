// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnage Wurm {6}{G}
//! Creature — Wurm, 6/6
//!
//! Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1
//! counters on it.)
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
// End of the generated card header.
// Phase draft 70e4449477c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnageWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::bloodthirst(3)])
    .card();
