// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephid's Embrace {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying and shroud. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Phase draft 8ffa925d9670: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZephidsEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::SHROUD)),
            ],
        }),
    ])
    .card();
