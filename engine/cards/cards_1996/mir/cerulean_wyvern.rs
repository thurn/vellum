// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerulean Wyvern {4}{U}
//! Creature — Drake, 3/3
//!
//! Flying, protection from green
// End of the generated card header.
// Provisional (unread dc452ae61bf7, rulings, ui): `just set debt` says what is left to settle.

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
