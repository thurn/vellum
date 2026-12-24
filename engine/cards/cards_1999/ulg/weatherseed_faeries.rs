// Generated from the card store by `just card header`: notes go below the end marker.
//! Weatherseed Faeries {2}{U}
//! Creature — Faerie, 2/1
//!
//! Flying, protection from red
// End of the generated card header.
// Provisional (unread ff30917cd87c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeatherseedFaeries
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
