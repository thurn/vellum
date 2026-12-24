// Generated from the card store by `just card header`: notes go below the end marker.
//! Archetype of Imagination {4}{U}{U}
//! Enchantment Creature — Human Wizard, 3/2
//!
//! Creatures you control have flying.
//! Creatures your opponents control lose flying and can't have or gain flying.
// End of the generated card header.
// Provisional (unread ca652ae94ff1, rulings, ui): `just set debt` says what is left to settle.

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
