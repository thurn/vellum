// Generated from the card store by `just card header`: notes go below the end marker.
//! Iridescent Angel {5}{W}{U}
//! Creature — Angel, 4/4
//!
//! Flying, protection from each color
// End of the generated card header.
// Provisional (unread d2e7604a1206, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IridescentAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::ALL))],
    })])
    .card();
