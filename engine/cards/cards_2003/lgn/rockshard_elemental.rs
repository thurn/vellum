// Generated from the card store by `just card header`: notes go below the end marker.
//! Rockshard Elemental {5}{R}{R}
//! Creature — Elemental, 4/3
//!
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Morph {4}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 20f4e9b3fc5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RockshardElemental
    .keywords(Keywords::DOUBLE_STRIKE)
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{R}{R}")))])
    .card();
