// Generated from the card store by `just card header`: notes go below the end marker.
//! Soltari Monk {W}{W}
//! Creature — Soltari Monk Cleric, 2/1
//!
//! Protection from black
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
// End of the generated card header.
// Provisional (unread 5978074f43a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoltariMonk
    .keywords(Keywords::SHADOW)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
