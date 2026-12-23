// Generated from the card store by `just card header`: notes go below the end marker.
//! Archetype of Aggression {1}{R}{R}
//! Enchantment Creature — Human Warrior, 3/2
//!
//! Creatures you control have trample.
//! Creatures your opponents control lose trample and can't have or gain trample.
// End of the generated card header.
// Phase draft dfad936c0a5b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchetypeOfAggression
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[
                Modification::LoseKeywords(Keywords::TRAMPLE),
                Modification::CantHaveKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
