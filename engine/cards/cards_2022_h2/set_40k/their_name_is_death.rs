// Generated from the card store by `just card header`: notes go below the end marker.
//! Their Name Is Death {3}{B}{B}{B}
//! Sorcery
//!
//! Destroy all nonartifact creatures.
// End of the generated card header.
// Phase draft dd484ef00d99: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheirNameIsDeath
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Types(Types::ARTIFACT)),
    ]))))])
    .card();
