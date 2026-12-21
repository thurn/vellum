// Generated from the card store by `just card header`: notes go below the end marker.
//! Barging Sergeant {4}{R}
//! Creature — Minotaur Soldier, 4/2
//!
//! Haste
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
// End of the generated card header.
// Phase draft c545c101a31e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BargingSergeant
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::mentor()])
    .card();
