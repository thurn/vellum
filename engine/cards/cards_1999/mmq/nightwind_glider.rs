// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightwind Glider {2}{W}
//! Creature — Human Rebel, 2/1
//!
//! Flying, protection from black
// End of the generated card header.
// Provisional (unread 9eaa580b4ced, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightwindGlider
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
