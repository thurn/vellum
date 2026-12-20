// Generated from the card store by `just card header`: notes go below the end marker.
//! Flashfires {3}{R}
//! Sorcery
//!
//! Destroy all Plains.
// End of the generated card header.
// Phase draft 7048b26d14f0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flashfires
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Plains))))])
    .card();
