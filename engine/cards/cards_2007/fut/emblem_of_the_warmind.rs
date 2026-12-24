// Generated from the card store by `just card header`: notes go below the end marker.
//! Emblem of the Warmind {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Creatures you control have haste.
// End of the generated card header.
// Provisional (unread 6008364c1c96, rulings, ui): `just set debt` says what is left to settle.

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
