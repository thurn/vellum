// Generated from the card store by `just card header`: notes go below the end marker.
//! Thermal Glider {2}{W}
//! Creature — Human Rebel, 2/1
//!
//! Flying, protection from red
// End of the generated card header.
// Provisional (unread f34b0d03d01c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThermalGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
