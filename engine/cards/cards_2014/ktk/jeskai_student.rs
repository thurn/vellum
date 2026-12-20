// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Student {1}{W}
//! Creature — Human Monk, 1/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 942c65e6b5c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiStudent
    .abilities(&[Ability::prowess()])
    .card();
