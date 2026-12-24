// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerulean Wyvern {4}{U}
//! Creature — Drake, 3/3
//!
//! Flying, protection from green
// End of the generated card header.
// Phase draft dc452ae61bf7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CeruleanWyvern
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::GREEN,
        ))],
    })])
    .card();
