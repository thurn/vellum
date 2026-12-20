// Generated from the card store by `just card header`: notes go below the end marker.
//! Ainok Tracker {5}{R}
//! Creature — Dog Scout, 3/3
//!
//! First strike
//! Morph {4}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 591a15ffc59e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AinokTracker
    .keywords(Keywords::FIRST_STRIKE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{R}")))])
    .card();
