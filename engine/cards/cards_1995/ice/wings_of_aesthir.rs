// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of Aesthir {W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+0 and has flying and first strike.
// End of the generated card header.
// Phase draft e00457956ac0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfAesthir
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::FIRST_STRIKE)),
            ],
        }),
    ])
    .card();
