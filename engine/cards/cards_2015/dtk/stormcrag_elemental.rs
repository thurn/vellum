// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormcrag Elemental {5}{R}
//! Creature — Elemental, 5/5
//!
//! Trample
//! Megamorph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 8212fd4e1757, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormcragElemental
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{4}{R}{R}")))])
    .card();
