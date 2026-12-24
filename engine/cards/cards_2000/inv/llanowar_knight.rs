// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Knight {G}{W}
//! Creature — Elf Knight, 2/2
//!
//! Protection from black
// End of the generated card header.
// Provisional (unread 64f53c51ef99, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarKnight
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
