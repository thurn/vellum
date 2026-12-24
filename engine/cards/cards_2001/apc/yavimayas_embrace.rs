// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya's Embrace {5}{G}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! Enchanted creature gets +2/+2 and has trample.
// End of the generated card header.
// Provisional (unread 63d06454d1f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayasEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
