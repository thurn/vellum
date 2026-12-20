// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenzied Rage {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1 and has menace. (It can't be blocked except by two or more
//! creatures.)
// End of the generated card header.
// Phase draft e2168cab9b62: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrenziedRage
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
    ])
    .card();
