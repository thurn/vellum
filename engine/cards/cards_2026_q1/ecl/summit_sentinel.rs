// Generated from the card store by `just card header`: notes go below the end marker.
//! Summit Sentinel {1}{U}
//! Creature — Elemental Soldier, 1/3
//!
//! When this creature dies, draw a card.
// End of the generated card header.
// Phase draft 1314c22f23a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummitSentinel
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
