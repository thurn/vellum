// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Zombie {B}{R}
//! Creature — Phyrexian Barbarian Zombie, 2/2
//!
//! Protection from white
// End of the generated card header.
// Provisional (unread 4f0043af838d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanZombie
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
