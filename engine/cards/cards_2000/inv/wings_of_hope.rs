// Generated from the card store by `just card header`: notes go below the end marker.
//! Wings of Hope {W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+3 and has flying.
// End of the generated card header.
// Provisional (unread 029c0530ab4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingsOfHope
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
