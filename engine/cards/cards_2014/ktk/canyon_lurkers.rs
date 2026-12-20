// Generated from the card store by `just card header`: notes go below the end marker.
//! Canyon Lurkers {4}{R}
//! Creature — Human Rogue, 5/2
//!
//! Morph {3}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 9600a096a544: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanyonLurkers
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{R}")))])
    .card();
