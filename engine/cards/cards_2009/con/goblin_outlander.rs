// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Outlander {B}{R}
//! Creature — Goblin Scout, 2/2
//!
//! Protection from white
// End of the generated card header.
// Phase draft 3dd14861eede: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinOutlander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
