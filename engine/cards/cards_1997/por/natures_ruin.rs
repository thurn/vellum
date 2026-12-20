// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Ruin {2}{B}
//! Sorcery
//!
//! Destroy all green creatures.
// End of the generated card header.
// Phase draft 18a611f44328: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesRuin
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::GREEN),
    ]))))])
    .card();
