// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Bell Monk {2}{W}
//! Creature — Human Monk, 2/2
//!
//! Vigilance
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft ba1c923b69d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonBellMonk
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::prowess()])
    .card();
