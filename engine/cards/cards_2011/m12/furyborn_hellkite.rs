// Generated from the card store by `just card header`: notes go below the end marker.
//! Furyborn Hellkite {4}{R}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Bloodthirst 6 (If an opponent was dealt damage this turn, this creature enters with six +1/+1
//! counters on it.)
//! Flying
// End of the generated card header.
// Phase draft 1cfdb6a7c6fa: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurybornHellkite
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::bloodthirst(6)])
    .card();
