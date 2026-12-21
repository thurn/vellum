// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulscour {7}{W}{W}{W}
//! Sorcery
//!
//! Destroy all nonartifact permanents.
// End of the generated card header.
// Phase draft d2c039d87cd0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Soulscour
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Not(&Filter::Types(
            Types::ARTIFACT,
        ))))),
    ])
    .card();
