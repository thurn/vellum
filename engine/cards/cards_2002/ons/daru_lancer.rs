// Generated from the card store by `just card header`: notes go below the end marker.
//! Daru Lancer {4}{W}{W}
//! Creature — Human Soldier, 3/4
//!
//! First strike
//! Morph {2}{W}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft ba0349ff6267: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaruLancer
    .keywords(Keywords::FIRST_STRIKE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{W}{W}")))])
    .card();
