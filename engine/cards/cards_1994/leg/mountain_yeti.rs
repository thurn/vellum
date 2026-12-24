// Generated from the card store by `just card header`: notes go below the end marker.
//! Mountain Yeti {2}{R}{R}
//! Creature — Yeti, 3/3
//!
//! Mountainwalk (This creature can't be blocked as long as defending player controls a Mountain.)
//! Protection from white
// End of the generated card header.
// Provisional (unread a5fcda8c8e5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MountainYeti
    .keywords(Keywords::MOUNTAINWALK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
