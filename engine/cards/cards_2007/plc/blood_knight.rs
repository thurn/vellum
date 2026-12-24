// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Knight {R}{R}
//! Creature — Human Knight, 2/2
//!
//! First strike, protection from white
// End of the generated card header.
// Provisional (unread 29fe3a83257d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodKnight
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
