// Generated from the card store by `just card header`: notes go below the end marker.
//! Zephid's Embrace {2}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying and shroud. (It can't be the target of spells or
//! abilities.)
// End of the generated card header.
// Provisional (unread 8ffa925d9670, rulings, ui): `just set debt` says what is left to settle.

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
