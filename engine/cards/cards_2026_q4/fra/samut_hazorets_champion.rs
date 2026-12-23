// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, Hazoret's Champion {1}{R}
//! Legendary Creature — Human Warrior Cleric, 2/2
//!
//! Creatures you control have haste.
// End of the generated card header.
// Phase draft a54fc1fce63d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamutHazoretsChampion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
