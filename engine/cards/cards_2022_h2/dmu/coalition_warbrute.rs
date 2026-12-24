// Generated from the card store by `just card header`: notes go below the end marker.
//! Coalition Warbrute {3}{R}
//! Creature — Minotaur Berserker, 3/4
//!
//! Enlist (As this creature attacks, you may tap a nonattacking creature you control without
//! summoning sickness. When you do, add its power to this creature's until end of turn.)
//! Trample
// End of the generated card header.
// Provisional (unread 34e953c06a40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalitionWarbrute
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::enlist()])
    .card();
