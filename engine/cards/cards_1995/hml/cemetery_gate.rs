// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Gate {2}{B}
//! Creature — Wall, 0/5
//!
//! Defender (This creature can't attack.)
//! Protection from black
// End of the generated card header.
// Provisional (unread 763a90969009, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CemeteryGate
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
