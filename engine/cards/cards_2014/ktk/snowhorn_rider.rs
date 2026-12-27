// Generated from the card store by `just card header`: notes go below the end marker.
//! Snowhorn Rider {3}{G}{U}{R}
//! Creature — Human Warrior, 5/5
//!
//! Trample
//! Morph {2}{G}{U}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (unread 7dccb726244d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowhornRider
    .keywords(Keywords::TRAMPLE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{G}{U}{R}")))])
    .card();
