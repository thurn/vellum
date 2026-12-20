// Generated from the card store by `just card header`: notes go below the end marker.
//! Anarchy {2}{R}{R}
//! Sorcery
//!
//! Destroy all white permanents.
// End of the generated card header.
// Phase draft b9be4fdb9b23: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Anarchy
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Colors(Colors::WHITE))))])
    .card();
