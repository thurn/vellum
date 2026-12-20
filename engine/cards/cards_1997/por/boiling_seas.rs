// Generated from the card store by `just card header`: notes go below the end marker.
//! Boiling Seas {3}{R}
//! Sorcery
//!
//! Destroy all Islands.
// End of the generated card header.
// Phase draft 7de614b5bbfb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoilingSeas
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Island))))])
    .card();
