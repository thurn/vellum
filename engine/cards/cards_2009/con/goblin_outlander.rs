// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Outlander {B}{R}
//! Creature — Goblin Scout, 2/2
//!
//! Protection from white
// End of the generated card header.
// Provisional (unread 3dd14861eede, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinOutlander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
