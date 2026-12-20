// Generated from the card store by `just card header`: notes go below the end marker.
//! Prodigious Growth {4}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +7/+7 and has trample.
// End of the generated card header.
// Phase draft 0671aa345e3e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProdigiousGrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(7, 7),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
    ])
    .card();
