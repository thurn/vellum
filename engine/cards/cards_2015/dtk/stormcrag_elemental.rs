// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormcrag Elemental {5}{R}
//! Creature — Elemental, 5/5
//!
//! Trample
//! Megamorph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 8212fd4e1757: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormcragElemental
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{4}{R}{R}")))])
    .card();
