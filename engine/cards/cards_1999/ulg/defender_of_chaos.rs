// Generated from the card store by `just card header`: notes go below the end marker.
//! Defender of Chaos {2}{R}
//! Creature — Human Knight, 2/1
//!
//! Flash
//! Protection from white
// End of the generated card header.
// Phase draft e8b7efccf527: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
