// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorehorn Minotaurs {2}{R}{R}
//! Creature — Minotaur Warrior, 3/3
//!
//! Bloodthirst 2 (If an opponent was dealt damage this turn, this creature enters with two +1/+1
//! counters on it.)
// End of the generated card header.
// Phase draft ebc24106e77b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorehornMinotaurs
    .abilities(&[Ability::bloodthirst(2)])
    .card();
