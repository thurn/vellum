// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtue's Ruin {2}{B}
//! Sorcery
//!
//! Destroy all white creatures.
// End of the generated card header.
// Phase draft fe6342d4b326: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VirtuesRuin
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::WHITE),
    ]))))])
    .card();
