// Generated from the card store by `just card header`: notes go below the end marker.
//! Perish {2}{B}
//! Sorcery
//!
//! Destroy all green creatures. They can't be regenerated.
// End of the generated card header.
// Phase draft 69a4166153dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Perish
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])))),
    ])
    .card();
