// Generated from the card store by `just card header`: notes go below the end marker.
//! Archetype of Finality {4}{B}{B}
//! Enchantment Creature — Gorgon, 2/3
//!
//! Creatures you control have deathtouch.
//! Creatures your opponents control lose deathtouch and can't have or gain deathtouch.
// End of the generated card header.
// Provisional (unread ffc5d7b3f9a6, rulings, ui): `just set debt` says what is left to settle.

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
