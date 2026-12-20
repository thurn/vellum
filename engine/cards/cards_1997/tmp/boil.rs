// Generated from the card store by `just card header`: notes go below the end marker.
//! Boil {3}{R}
//! Instant
//!
//! Destroy all Islands.
// End of the generated card header.
// Phase draft e3a64206d258: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Boil
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Island))))])
    .card();
