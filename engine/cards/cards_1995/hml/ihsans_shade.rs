// Generated from the card store by `just card header`: notes go below the end marker.
//! Ihsan's Shade {3}{B}{B}{B}
//! Legendary Creature — Shade Knight, 5/5
//!
//! Protection from white
// End of the generated card header.
// Phase draft d89c6507a403: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IhsansShade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
