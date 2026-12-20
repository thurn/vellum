// Generated from the card store by `just card header`: notes go below the end marker.
//! Madcap Skills {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+0 and has menace.
// End of the generated card header.
// Phase draft cacfd0c3fddf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadcapSkills
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
    ])
    .card();
