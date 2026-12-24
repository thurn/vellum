// Generated from the card store by `just card header`: notes go below the end marker.
//! Karoo Meerkat {1}{G}
//! Creature — Mongoose, 2/1
//!
//! Protection from blue
// End of the generated card header.
// Provisional (unread 7bae125bdea6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarooMeerkat
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLUE,
        ))],
    })])
    .card();
