// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Calcify {5}{W}{W}
//! Sorcery
//!
//! Destroy all nonwhite creatures.
// End of the generated card header.
// Phase draft 54b5e5ebb5a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassCalcify
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Colors(Colors::WHITE)),
    ]))))])
    .card();
