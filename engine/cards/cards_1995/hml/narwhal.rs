// Generated from the card store by `just card header`: notes go below the end marker.
//! Narwhal {2}{U}{U}
//! Creature — Whale, 2/2
//!
//! First strike, protection from red
// End of the generated card header.
// Provisional (unread d6e366a918c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Narwhal
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
