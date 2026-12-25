// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephyr Net {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has defender and flying.
// End of the generated card header.
// Provisional (unread 7b6fa496fc67, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephyrNet
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEFENDER),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
