// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunblast Angel {4}{W}{W}
//! Creature — Angel, 4/5
//!
//! Flying
//! When this creature enters, destroy all tapped creatures.
// End of the generated card header.
// Provisional (unread 5b7afe31215d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunblastAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Tapped,
    ]))))])
    .card();
