// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Orzhova {1}{W/B}{W/B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying and lifelink.
// End of the generated card header.
// Phase draft aedb185c62a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfOrzhova
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::LIFELINK)),
            ],
        }),
    ])
    .card();
