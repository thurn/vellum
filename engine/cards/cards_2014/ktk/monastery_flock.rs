// Generated from the card store by `just card header`: notes go below the end marker.
//! Monastery Flock {2}{U}
//! Creature — Bird, 0/5
//!
//! Defender, flying
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 91fc5b40c3da: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonasteryFlock
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
