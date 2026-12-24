// Generated from the card store by `just card header`: notes go below the end marker.
//! Melesse Spirit {3}{W}{W}
//! Creature — Angel Spirit, 3/3
//!
//! Flying, protection from black
// End of the generated card header.
// Phase draft a58253611b1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MelesseSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
