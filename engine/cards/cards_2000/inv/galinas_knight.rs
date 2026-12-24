// Generated from the card store by `just card header`: notes go below the end marker.
//! Galina's Knight {W}{U}
//! Creature — Merfolk Knight, 2/2
//!
//! Protection from red
// End of the generated card header.
// Phase draft 8facd1d8d4ec: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalinasKnight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
