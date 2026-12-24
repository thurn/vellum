// Generated from the card store by `just card header`: notes go below the end marker.
//! Misthoof Kirin {2}{W}
//! Creature — Kirin, 2/1
//!
//! Flying, vigilance
//! Megamorph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 9acc07faca8a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisthoofKirin
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{1}{W}")))])
    .card();
