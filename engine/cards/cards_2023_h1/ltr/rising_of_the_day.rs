// Generated from the card store by `just card header`: notes go below the end marker.
//! Rising of the Day {2}{R}
//! Enchantment
//!
//! Creatures you control have haste.
//! Legendary creatures you control get +1/+0.
// End of the generated card header.
// Phase draft 1dde239d8fdf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RisingOfTheDay
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
    ])
    .card();
