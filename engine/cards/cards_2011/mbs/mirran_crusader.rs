// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirran Crusader {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Double strike, protection from black and from green
// End of the generated card header.
// Phase draft 71de558bd044: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirranCrusader
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK.union(Colors::GREEN),
        ))],
    })])
    .card();
