// Generated from the card store by `just card header`: notes go below the end marker.
//! Defender of Law {2}{W}
//! Creature — Human Knight, 2/1
//!
//! Flash
//! Protection from red
// End of the generated card header.
// Provisional (unread c4b8c5faa394, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefenderOfLaw
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
