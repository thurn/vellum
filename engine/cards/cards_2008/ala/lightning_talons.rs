// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Talons {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+0 and has first strike. (It deals combat damage before creatures
//! without first strike.)
// End of the generated card header.
// Phase draft 0e5d2a15ae28: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningTalons
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
