// Generated from the card store by `just card header`: notes go below the end marker.
//! Oraxid {3}{U}
//! Creature — Crab Beast, 2/3
//!
//! Protection from red
// End of the generated card header.
// Provisional (unread 20a6ed94cb3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Oraxid
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
