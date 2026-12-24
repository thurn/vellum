// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Outlander {W}{U}
//! Artifact Creature — Vedalken Scout, 2/2
//!
//! Protection from red
// End of the generated card header.
// Provisional (unread f1f99d3d87ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenOutlander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
