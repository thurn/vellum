// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, Hazoret's Champion {1}{R}
//! Legendary Creature — Human Warrior Cleric, 2/2
//!
//! Creatures you control have haste.
// End of the generated card header.
// Provisional (unread a54fc1fce63d, rulings, ui): `just set debt` says what is left to settle.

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
