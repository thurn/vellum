// Generated from the card store by `just card header`: notes go below the end marker.
//! Scalebane's Elite {3}{G}{W}
//! Creature — Human Soldier, 4/4
//!
//! Protection from black
// End of the generated card header.
// Provisional (unread eace99809288, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScalebanesElite
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
