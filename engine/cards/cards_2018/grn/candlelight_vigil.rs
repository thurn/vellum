// Generated from the card store by `just card header`: notes go below the end marker.
//! Candlelight Vigil {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+2 and has vigilance.
// End of the generated card header.
// Phase draft 9f3f84b7c0d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CandlelightVigil
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card();
