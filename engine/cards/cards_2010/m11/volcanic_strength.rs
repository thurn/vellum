// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Strength {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has mountainwalk. (It can't be blocked as long as defending
//! player controls a Mountain.)
// End of the generated card header.
// Phase draft e610cb5eab65: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicStrength
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MOUNTAINWALK),
            ],
        }),
    ])
    .card();
