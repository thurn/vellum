// Generated from the card store by `just card header`: notes go below the end marker.
//! Marsh Hulk {4}{B}{B}
//! Creature — Zombie Ogre, 4/6
//!
//! Megamorph {6}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft b1d1934678ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshHulk
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{6}{B}")))])
    .card();
