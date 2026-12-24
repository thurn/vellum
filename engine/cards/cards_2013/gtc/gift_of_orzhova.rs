// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Orzhova {1}{W/B}{W/B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying and lifelink.
// End of the generated card header.
// Provisional (unread aedb185c62a8, rulings, ui): `just set debt` says what is left to settle.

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
