// Generated from the card store by `just card header`: notes go below the end marker.
//! Defender of Chaos {2}{R}
//! Creature — Human Knight, 2/1
//!
//! Flash
//! Protection from white
// End of the generated card header.
// Provisional (unread e8b7efccf527, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefenderOfChaos
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::WHITE,
        ))],
    })])
    .card();
