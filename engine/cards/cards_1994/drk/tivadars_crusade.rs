// Generated from the card store by `just card header`: notes go below the end marker.
//! Tivadar's Crusade {1}{W}{W}
//! Sorcery
//!
//! Destroy all Goblins.
// End of the generated card header.
// Phase draft 666427c352ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TivadarsCrusade
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Subtype(Subtype::Goblin))))])
    .card();
