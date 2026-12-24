// Generated from the card store by `just card header`: notes go below the end marker.
//! Kree Commandos {2}{W}
//! Creature — Kree Soldier Villain, 2/1
//!
//! Flying, vigilance
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread 8800c7fe143d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KreeCommandos
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::prowess()])
    .card();
