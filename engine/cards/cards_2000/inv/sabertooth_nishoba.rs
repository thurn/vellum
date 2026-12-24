// Generated from the card store by `just card header`: notes go below the end marker.
//! Sabertooth Nishoba {4}{G}{W}
//! Creature — Cat Beast Warrior, 5/5
//!
//! Trample, protection from blue and from red
// End of the generated card header.
// Provisional (unread e0d8d9e492d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SabertoothNishoba
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE.union(Colors::RED),
        ))],
    })])
    .card();
