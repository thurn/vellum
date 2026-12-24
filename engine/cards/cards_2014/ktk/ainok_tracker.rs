// Generated from the card store by `just card header`: notes go below the end marker.
//! Ainok Tracker {5}{R}
//! Creature — Dog Scout, 3/3
//!
//! First strike
//! Morph {4}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 591a15ffc59e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AinokTracker
    .keywords(Keywords::FIRST_STRIKE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{R}")))])
    .card();
