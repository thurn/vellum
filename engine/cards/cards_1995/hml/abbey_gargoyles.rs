// Generated from the card store by `just card header`: notes go below the end marker.
//! Abbey Gargoyles {2}{W}{W}{W}
//! Creature — Gargoyle, 3/4
//!
//! Flying, protection from red
// End of the generated card header.
// Provisional (unread 49fbc5ae73a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbbeyGargoyles
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
