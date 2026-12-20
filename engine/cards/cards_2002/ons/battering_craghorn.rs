// Generated from the card store by `just card header`: notes go below the end marker.
//! Battering Craghorn {2}{R}{R}
//! Creature — Goat Beast, 3/1
//!
//! First strike
//! Morph {1}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 00c8f32953e2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteringCraghorn
    .keywords(Keywords::FIRST_STRIKE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{R}{R}")))])
    .card();
