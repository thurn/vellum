// Generated from the card store by `just card header`: notes go below the end marker.
//! Archetype of Finality {4}{B}{B}
//! Enchantment Creature — Gorgon, 2/3
//!
//! Creatures you control have deathtouch.
//! Creatures your opponents control lose deathtouch and can't have or gain deathtouch.
// End of the generated card header.
// Phase draft ffc5d7b3f9a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchetypeOfFinality
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[
                Modification::LoseKeywords(Keywords::DEATHTOUCH),
                Modification::CantHaveKeywords(Keywords::DEATHTOUCH),
            ],
        }),
    ])
    .card();
