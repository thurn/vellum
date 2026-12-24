// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Brushmaster {1}{U}{R}{W}
//! Creature — Orc Monk, 2/4
//!
//! Double strike
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 9e5644d7d029, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiBrushmaster
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::prowess()])
    .card();
