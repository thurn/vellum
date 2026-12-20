// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Corrosion {2}{G}{G}
//! Sorcery
//!
//! Destroy all artifacts.
// End of the generated card header.
// Phase draft 9c3015c4136b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreepingCorrosion
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ARTIFACT))))])
    .card();
