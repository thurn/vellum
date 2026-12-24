// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Sunstriker {1}{W}{W}
//! Creature — Bird Warrior, 1/1
//!
//! Flying
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Megamorph {4}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (unread 5eab2caa5786, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenSunstriker
    .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::FLYING))
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{4}{W}")))])
    .card();
