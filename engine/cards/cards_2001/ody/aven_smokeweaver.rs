// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Smokeweaver {2}{U}{U}
//! Creature — Bird Soldier, 2/3
//!
//! Flying, protection from red
// End of the generated card header.
// Phase draft 7b82d122d64c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenSmokeweaver
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
