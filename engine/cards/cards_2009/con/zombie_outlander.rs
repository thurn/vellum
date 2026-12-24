// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Outlander {U}{B}
//! Creature — Zombie Scout, 2/2
//!
//! Protection from green
// End of the generated card header.
// Provisional (unread e491f39eb240, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZombieOutlander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::GREEN,
        ))],
    })])
    .card();
