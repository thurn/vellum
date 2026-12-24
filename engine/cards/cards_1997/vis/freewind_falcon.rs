// Generated from the card store by `just card header`: notes go below the end marker.
//! Freewind Falcon {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying, protection from red
// End of the generated card header.
// Phase draft f42127dcf802: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreewindFalcon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
