// Generated from the card store by `just card header`: notes go below the end marker.
//! Epic Proportions {4}{G}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +5/+5 and has trample.
// End of the generated card header.
// Provisional (unread 8233264caff1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpicProportions
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(5, 5),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
