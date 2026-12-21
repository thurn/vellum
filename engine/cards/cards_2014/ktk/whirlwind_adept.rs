// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind Adept {4}{U}
//! Creature — Djinn Monk, 4/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft ffcf28a64bba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlwindAdept
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::prowess()])
    .card();
