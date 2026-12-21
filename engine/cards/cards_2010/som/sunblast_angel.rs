// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunblast Angel {4}{W}{W}
//! Creature — Angel, 4/5
//!
//! Flying
//! When this creature enters, destroy all tapped creatures.
// End of the generated card header.
// Phase draft 5b7afe31215d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunblastAngel
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Tapped,
    ]))))])
    .card();
