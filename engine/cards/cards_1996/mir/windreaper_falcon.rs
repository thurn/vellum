// Generated from the card store by `just card header`: notes go below the end marker.
//! Windreaper Falcon {1}{R}{G}
//! Creature — Bird, 1/1
//!
//! Flying, protection from blue
// End of the generated card header.
// Provisional (unread 0b6afa5a75da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindreaperFalcon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE,
        ))],
    })])
    .card();
