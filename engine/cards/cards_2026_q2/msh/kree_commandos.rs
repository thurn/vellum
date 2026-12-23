// Generated from the card store by `just card header`: notes go below the end marker.
//! Kree Commandos {2}{W}
//! Creature — Kree Soldier Villain, 2/1
//!
//! Flying, vigilance
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 8800c7fe143d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KreeCommandos
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::prowess()])
    .card();
