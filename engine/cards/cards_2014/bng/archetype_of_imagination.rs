// Generated from the card store by `just card header`: notes go below the end marker.
//! Archetype of Imagination {4}{U}{U}
//! Enchantment Creature — Human Wizard, 3/2
//!
//! Creatures you control have flying.
//! Creatures your opponents control lose flying and can't have or gain flying.
// End of the generated card header.
// Phase draft ca652ae94ff1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchetypeOfImagination
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[
                Modification::LoseKeywords(Keywords::FLYING),
                Modification::CantHaveKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
