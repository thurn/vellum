// Generated from the card store by `just card header`: notes go below the end marker.
//! Darkest Hour {B}
//! Enchantment
//!
//! All creatures are black.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkestHour
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature()),
        condition: None,
        modifications: &[Modification::SetColors(Colors::BLACK)],
    })])
    .card();
