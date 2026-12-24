// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind Adept {4}{U}
//! Creature — Djinn Monk, 4/2
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread ffcf28a64bba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlwindAdept
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::prowess()])
    .card();
