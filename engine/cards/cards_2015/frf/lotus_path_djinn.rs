// Generated from the card store by `just card header`: notes go below the end marker.
//! Lotus Path Djinn {3}{U}
//! Creature — Djinn Monk, 2/3
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft 4e57b355f590: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LotusPathDjinn
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();
