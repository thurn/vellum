// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Light {2}{W}
//! Creature — Wall, 1/5
//!
//! Defender (This creature can't attack.)
//! Protection from black
// End of the generated card header.
// Provisional (unread 0fc05d2b941b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfLight
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK,
        ))],
    })])
    .card();
