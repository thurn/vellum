// Generated from the card store by `just card header`: notes go below the end marker.
//! Emblem of the Warmind {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Creatures you control have haste.
// End of the generated card header.
// Phase draft 6008364c1c96: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmblemOfTheWarmind
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .card();
