// Generated from the card store by `just card header`: notes go below the end marker.
//! Sagu Archer {4}{G}
//! Creature — Snake Archer, 2/5
//!
//! Reach (This creature can block creatures with flying.)
//! Morph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft bbb6f7e4b5ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaguArcher
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{G}")))])
    .card();
