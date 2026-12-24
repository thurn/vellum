// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Barbarian {R}{G}
//! Creature — Elf Barbarian, 2/2
//!
//! Protection from blue
// End of the generated card header.
// Provisional (unread c8d5a7b80f0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaBarbarian
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE,
        ))],
    })])
    .card();
