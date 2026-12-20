// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravages of War {3}{W}
//! Sorcery
//!
//! Destroy all lands.
// End of the generated card header.
// Phase draft 6b9f22902e74: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagesOfWar
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::LAND))))])
    .card();
