// Generated from the card store by `just card header`: notes go below the end marker.
//! Armageddon {3}{W}
//! Sorcery
//!
//! Destroy all lands.
// End of the generated card header.
// Phase draft 729d7d4d94ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Armageddon
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::LAND))))])
    .card();
