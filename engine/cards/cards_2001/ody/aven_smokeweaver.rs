// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Smokeweaver {2}{U}{U}
//! Creature — Bird Soldier, 2/3
//!
//! Flying, protection from red
// End of the generated card header.
// Provisional (unread 7b82d122d64c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenSmokeweaver
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
