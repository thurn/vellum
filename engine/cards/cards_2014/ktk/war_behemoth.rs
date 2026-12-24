// Generated from the card store by `just card header`: notes go below the end marker.
//! War Behemoth {5}{W}
//! Creature — Beast, 3/6
//!
//! Morph {4}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 7a1906c7255f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarBehemoth
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{W}")))])
    .card();
