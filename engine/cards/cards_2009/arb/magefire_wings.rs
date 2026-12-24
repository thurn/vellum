// Generated from the card store by `just card header`: notes go below the end marker.
//! Magefire Wings {U}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and has flying.
// End of the generated card header.
// Provisional (unread 9095049336bb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagefireWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
