// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra's Embrace {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying and vigilance. (Attacking doesn't cause it to tap.)
// End of the generated card header.
// Provisional (unread 8d3e1fc2bf5d, rulings, ui): `just set debt` says what is left to settle.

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
