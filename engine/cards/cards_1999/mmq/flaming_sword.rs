// Generated from the card store by `just card header`: notes go below the end marker.
//! Flaming Sword {1}{R}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +1/+0 and has first strike.
// End of the generated card header.
// Phase draft 8607d2ed7413: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamingSword
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
