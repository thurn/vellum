// Generated from the card store by `just card header`: notes go below the end marker.
//! Valeron Outlander {G}{W}
//! Creature — Human Scout, 2/2
//!
//! Protection from black
// End of the generated card header.
// Provisional (unread efd242e9f053, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValeronOutlander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
