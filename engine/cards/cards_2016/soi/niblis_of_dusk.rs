// Generated from the card store by `just card header`: notes go below the end marker.
//! Niblis of Dusk {2}{U}
//! Creature — Spirit, 2/1
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft be8a82c5a30b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiblisOfDusk
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
