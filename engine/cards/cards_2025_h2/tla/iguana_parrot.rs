// Generated from the card store by `just card header`: notes go below the end marker.
//! Iguana Parrot {2}{U}
//! Creature — Lizard Bird Pirate, 2/2
//!
//! Flying, vigilance
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// End of the generated card header.
// Phase draft e04b4b2d2918: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IguanaParrot
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::prowess()])
    .card();
