// Generated from the card store by `just card header`: notes go below the end marker.
//! Melesse Spirit {3}{W}{W}
//! Creature — Angel Spirit, 3/3
//!
//! Flying, protection from black
// End of the generated card header.
// Provisional (unread a58253611b1e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MelesseSpirit
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
