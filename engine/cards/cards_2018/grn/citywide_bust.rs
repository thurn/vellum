// Generated from the card store by `just card header`: notes go below the end marker.
//! Citywide Bust {1}{W}{W}
//! Sorcery
//!
//! Destroy all creatures with toughness 4 or greater.
// End of the generated card header.
// Phase draft bfbd19bc28c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitywideBust
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        toughness_at_least(4),
    ]))))])
    .card();
