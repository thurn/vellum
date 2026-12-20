// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Brushmaster {1}{U}{R}{W}
//! Creature — Orc Monk, 2/4
//!
//! Double strike
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 9e5644d7d029: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiBrushmaster
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::prowess()])
    .card();
