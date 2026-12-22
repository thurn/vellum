// Generated from the card store by `just card header`: notes go below the end marker.
//! Village Bell-Ringer {2}{W}
//! Creature — Human Scout, 1/4
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, untap all creatures you control.
// End of the generated card header.
// Phase draft e213a8f13ebb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VillageBellRinger
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&Effect::Untap(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))))])
    .card();
