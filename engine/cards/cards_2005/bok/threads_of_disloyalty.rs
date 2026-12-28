// Generated from the card store by `just card header`: notes go below the end marker.
//! Threads of Disloyalty {1}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature with mana value 2 or less
//! You control enchanted creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreadsOfDisloyalty
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            mana_value_at_most(2),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();
