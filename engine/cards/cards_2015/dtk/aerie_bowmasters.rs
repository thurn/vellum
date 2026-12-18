// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerie Bowmasters {2}{G}{G}
//! Creature — Dog Archer, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! Megamorph {5}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 001e47f4d61a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerieBowmasters
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{5}{G}")))])
    .card();
