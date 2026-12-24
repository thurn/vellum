// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian Zombie {U}{B}
//! Creature — Merfolk Zombie, 2/2
//!
//! Protection from green
// End of the generated card header.
// Provisional (unread 42859cdcc85d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VodalianZombie
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::GREEN,
        ))],
    })])
    .card();
