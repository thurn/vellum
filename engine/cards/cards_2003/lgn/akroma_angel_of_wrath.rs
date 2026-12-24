// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma, Angel of Wrath {5}{W}{W}{W}
//! Legendary Creature — Angel, 6/6
//!
//! Flying, first strike, vigilance, trample, haste, protection from black and from red
// End of the generated card header.
// Phase draft b6bcf93f97b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkromaAngelOfWrath
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::HASTE)
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(
            Colors::BLACK.union(Colors::RED),
        ))],
    })])
    .card();
