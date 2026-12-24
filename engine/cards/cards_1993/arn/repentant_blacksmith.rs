// Generated from the card store by `just card header`: notes go below the end marker.
//! Repentant Blacksmith {1}{W}
//! Creature — Human, 1/2
//!
//! Protection from red
// End of the generated card header.
// Provisional (unread f553e0fe70a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepentantBlacksmith
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
