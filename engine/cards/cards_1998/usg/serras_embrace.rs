// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Embrace {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying and vigilance. (Attacking doesn't cause it to tap.)
// End of the generated card header.
// Phase draft 8d3e1fc2bf5d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerrasEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
            ],
        }),
    ])
    .card();
