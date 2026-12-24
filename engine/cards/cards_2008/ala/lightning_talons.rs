// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Talons {2}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+0 and has first strike. (It deals combat damage before creatures
//! without first strike.)
// End of the generated card header.
// Provisional (unread 0e5d2a15ae28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningTalons
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
    ])
    .card();
