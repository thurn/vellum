// Generated from the card store by `just card header`: notes go below the end marker.
//! Misthoof Kirin {2}{W}
//! Creature — Kirin, 2/1
//!
//! Flying, vigilance
//! Megamorph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Phase draft 9acc07faca8a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisthoofKirin
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{1}{W}")))])
    .card();
