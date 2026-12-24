// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazerider Drake {2}{W}{U}
//! Creature — Drake, 2/3
//!
//! Flying, protection from red
// End of the generated card header.
// Provisional (unread a5a1f41ab903, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HazeriderDrake
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
