// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Cleansing {3}{W}{W}{W}
//! Sorcery
//!
//! Destroy all nonland permanents.
// End of the generated card header.
// Phase draft 59459bcb3f05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarCleansing
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::Not(&Filter::Types(
            Types::LAND,
        ))))),
    ])
    .card();
