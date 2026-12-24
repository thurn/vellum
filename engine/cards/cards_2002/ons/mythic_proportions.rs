// Generated from the card store by `just card header`: notes go below the end marker.
//! Mythic Proportions {4}{G}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +8/+8 and has trample.
// End of the generated card header.
// Provisional (unread b43b250ab7a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythicProportions
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(8, 8),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
