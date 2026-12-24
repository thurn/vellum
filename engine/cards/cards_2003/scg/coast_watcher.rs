// Generated from the card store by `just card header`: notes go below the end marker.
//! Coast Watcher {1}{U}
//! Creature — Bird Soldier, 1/1
//!
//! Flying, protection from green
// End of the generated card header.
// Phase draft 4aa72a716725: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastWatcher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::GREEN,
        ))],
    })])
    .card();
