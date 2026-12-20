// Generated from the card store by `just card header`: notes go below the end marker.
//! Mythic Proportions {4}{G}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +8/+8 and has trample.
// End of the generated card header.
// Phase draft b43b250ab7a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
