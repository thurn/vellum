// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskrider Falcon {1}{W}
//! Creature — Bird, 1/1
//!
//! Flying, protection from black
// End of the generated card header.
// Provisional (unread 8aa449fc7bb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskriderFalcon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
