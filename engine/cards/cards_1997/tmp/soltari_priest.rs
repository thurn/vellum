// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Priest {W}{W}
//! Creature — Soltari Cleric, 2/1
//!
//! Protection from red
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
// End of the generated card header.
// Provisional (unread 48187890b9b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariPriest
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
