// Generated from the card store by `just card header`: notes go below the end marker.
//! Crude Rampart {3}{W}
//! Creature — Wall, 4/5
//!
//! Defender (This creature can't attack.)
//! Morph {4}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft faf1754f2df3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrudeRampart
    .keywords(Keywords::DEFENDER)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{W}")))])
    .card();
