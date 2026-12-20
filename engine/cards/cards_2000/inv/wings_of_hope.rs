// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of Hope {W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+3 and has flying.
// End of the generated card header.
// Phase draft 029c0530ab4f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfHope
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
