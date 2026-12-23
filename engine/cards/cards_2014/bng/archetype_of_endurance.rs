// Generated from the card store by `just card header`: notes go below the end marker.
//! Archetype of Endurance {6}{G}{G}
//! Enchantment Creature — Boar, 6/5
//!
//! Creatures you control have hexproof.
//! Creatures your opponents control lose hexproof and can't have or gain hexproof.
// End of the generated card header.
// Phase draft 21e7e573eb3b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchetypeOfEndurance
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[
                Modification::LoseKeywords(Keywords::HEXPROOF),
                Modification::CantHaveKeywords(Keywords::HEXPROOF),
            ],
        }),
    ])
    .card();
