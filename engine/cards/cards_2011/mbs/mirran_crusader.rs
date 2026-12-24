// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirran Crusader {1}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Double strike, protection from black and from green
// End of the generated card header.
// Provisional (unread 71de558bd044, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirranCrusader
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK.union(Colors::GREEN),
        ))],
    })])
    .card();
