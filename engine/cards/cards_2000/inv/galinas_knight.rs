// Generated from the card store by `just card header`: notes go below the end marker.
//! Galina's Knight {W}{U}
//! Creature — Merfolk Knight, 2/2
//!
//! Protection from red
// End of the generated card header.
// Provisional (unread 8facd1d8d4ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GalinasKnight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
